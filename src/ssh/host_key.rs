#![allow(dead_code)]

use crate::domain::errors::{AppError, AppResult};
use crate::storage::database::now_iso;
use rusqlite::{Connection, params};
use russh::keys::{HashAlg, PublicKeyOrCertificate};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostKeyInfo {
    pub algorithm: String,
    pub fingerprint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostKeyVerification {
    FirstSeen,
    Matched,
    Mismatch { expected: String, observed: String },
}

pub fn from_public_key(key: &PublicKeyOrCertificate) -> HostKeyInfo {
    let public = key.public_key();
    HostKeyInfo {
        algorithm: public.algorithm().as_str().to_string(),
        fingerprint: public.fingerprint(HashAlg::Sha256).to_string(),
    }
}

pub fn verify_against_stored(
    stored: Option<&HostKeyInfo>,
    observed: &HostKeyInfo,
) -> HostKeyVerification {
    match stored {
        None => HostKeyVerification::FirstSeen,
        Some(expected) if expected.fingerprint == observed.fingerprint => {
            HostKeyVerification::Matched
        }
        Some(expected) => HostKeyVerification::Mismatch {
            expected: expected.fingerprint.clone(),
            observed: observed.fingerprint.clone(),
        },
    }
}

pub fn get(conn: &Connection, host: &str, port: u16) -> AppResult<Option<HostKeyInfo>> {
    let mut stmt = conn.prepare(
        "SELECT algorithm, fingerprint FROM ssh_host_keys
         WHERE host = ?1 AND port = ?2
         ORDER BY last_verified_at DESC, first_seen_at DESC LIMIT 1",
    )?;
    let mut rows = stmt.query(params![host, port as i64])?;
    match rows.next()? {
        Some(row) => Ok(Some(HostKeyInfo {
            algorithm: row.get(0)?,
            fingerprint: row.get(1)?,
        })),
        None => Ok(None),
    }
}

pub fn trust(conn: &Connection, host: &str, port: u16, info: &HostKeyInfo) -> AppResult<()> {
    let ts = now_iso();
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "DELETE FROM ssh_host_keys WHERE host = ?1 AND port = ?2",
        params![host, port as i64],
    )?;
    tx.execute(
        "INSERT INTO ssh_host_keys (id, host, port, algorithm, fingerprint, first_seen_at, last_verified_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![
            uuid::Uuid::new_v4().to_string(),
            host,
            port as i64,
            info.algorithm,
            info.fingerprint,
            ts
        ],
    )?;
    tx.commit()?;
    Ok(())
}

pub fn mark_verified(conn: &Connection, host: &str, port: u16) -> AppResult<()> {
    conn.execute(
        "UPDATE ssh_host_keys SET last_verified_at = ?3 WHERE host = ?1 AND port = ?2",
        params![host, port as i64, now_iso()],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, host: &str, port: u16) -> AppResult<()> {
    conn.execute(
        "DELETE FROM ssh_host_keys WHERE host = ?1 AND port = ?2",
        params![host, port as i64],
    )?;
    Ok(())
}

pub fn require_stored(
    conn: &Connection,
    host: &str,
    port: u16,
) -> AppResult<Option<HostKeyInfo>> {
    let info = get(conn, host, port)?;
    if info.is_none() {
        return Err(AppError::Ssh(
            "Host key has not been verified for this server yet.".to_string(),
        ));
    }
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::errors::AppError;
    use uuid::Uuid;

    fn open_temp_db() -> Connection {
        let path = std::env::temp_dir().join(format!("rim-hostkey-{}.db", Uuid::new_v4()));
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
            .unwrap();
        conn
    }

    fn info(fp: &str) -> HostKeyInfo {
        HostKeyInfo {
            algorithm: "ssh-ed25519".into(),
            fingerprint: fp.into(),
        }
    }

    #[test]
    fn host_key_trust_lookup_and_mismatch() {
        let conn = open_temp_db();
        let key = info("SHA256:abc123");
        assert_eq!(
            verify_against_stored(None, &key),
            HostKeyVerification::FirstSeen
        );
        assert!(require_stored(&conn, "10.10.10.1", 22).is_err());

        trust(&conn, "10.10.10.1", 22, &key).unwrap();
        assert_eq!(get(&conn, "10.10.10.1", 22).unwrap(), Some(key.clone()));
        assert_eq!(
            verify_against_stored(Some(&key), &key),
            HostKeyVerification::Matched
        );
        assert_eq!(get(&conn, "10.10.10.1", 2222).unwrap(), None);

        let changed = info("SHA256:def456");
        assert_eq!(
            verify_against_stored(Some(&key), &changed),
            HostKeyVerification::Mismatch {
                expected: "SHA256:abc123".into(),
                observed: "SHA256:def456".into(),
            }
        );
        trust(&conn, "10.10.10.1", 22, &changed).unwrap();
        assert_eq!(get(&conn, "10.10.10.1", 22).unwrap(), Some(changed));
        delete(&conn, "10.10.10.1", 22).unwrap();
        assert_eq!(get(&conn, "10.10.10.1", 22).unwrap(), None);
    }

    #[test]
    fn fingerprint_from_generated_key_is_sha256() {
        use russh::keys::ssh_key::public::{Ed25519PublicKey, KeyData};
        use russh::keys::PublicKey;
        let public = PublicKey::new(KeyData::Ed25519(Ed25519PublicKey([7u8; 32])), "");
        let info = from_public_key(&PublicKeyOrCertificate::from(public));
        assert_eq!(info.algorithm, "ssh-ed25519");
        assert!(info.fingerprint.starts_with("SHA256:"));
    }

    #[test]
    fn app_error_user_message_is_clean() {
        let err = AppError::Ssh("Host key berubah.".into());
        assert_eq!(err.user_message(), "Host key berubah.");
    }
}
