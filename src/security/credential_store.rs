use crate::domain::errors::{AppError, AppResult};
use crate::security::encryption;
use crate::storage::database::now_iso;
use rusqlite::{Connection, params};

pub struct CredentialStore {
    key: [u8; encryption::KEY_LEN],
}

impl Drop for CredentialStore {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.key.zeroize();
    }
}

struct VerifierRecord {
    salt: Vec<u8>,
    nonce: Vec<u8>,
    ciphertext: Vec<u8>,
}

fn load_verifier(conn: &Connection) -> AppResult<Option<VerifierRecord>> {
    let mut stmt = conn.prepare(
        "SELECT verifier_salt, verifier_nonce, verifier_ciphertext FROM credential_meta WHERE id=1",
    )?;
    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        Ok(Some(VerifierRecord {
            salt: row.get(0)?,
            nonce: row.get(1)?,
            ciphertext: row.get(2)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn is_initialized(conn: &Connection) -> AppResult<bool> {
    Ok(load_verifier(conn)?.is_some())
}

pub fn setup(conn: &Connection, master: &str) -> AppResult<CredentialStore> {
    if master.len() < 8 {
        return Err(AppError::Credential(
            "Master password must be at least 8 characters.".to_string(),
        ));
    }
    if is_initialized(conn)? {
        return Err(AppError::Credential(
            "A master password is already configured for this database.".to_string(),
        ));
    }

    let salt = encryption::generate_salt()?;
    let key = encryption::derive_key(master, &salt)?;
    let (ciphertext, nonce) = encryption::encrypt(&key, encryption::VERIFIER_MARKER)?;
    let ts = now_iso();
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO credential_meta (id, verifier_salt, verifier_nonce, verifier_ciphertext, created_at, updated_at)
         VALUES (1, ?1, ?2, ?3, ?4, ?4)",
        params![salt.as_slice(), nonce.as_slice(), ciphertext, ts],
    )?;
    tx.commit()?;
    Ok(CredentialStore { key })
}

pub fn unlock(conn: &Connection, master: &str) -> AppResult<CredentialStore> {
    let Some(verifier) = load_verifier(conn)? else {
        return Err(AppError::Credential(
            "Master password has not been set up for this database.".to_string(),
        ));
    };
    let key = encryption::derive_key(master, &verifier.salt)?;
    match encryption::decrypt(&key, &verifier.ciphertext, &verifier.nonce) {
        Ok(plain) if plain == encryption::VERIFIER_MARKER => Ok(CredentialStore { key }),
        Ok(_) => Err(AppError::Credential("Unrecognized credential verifier data.".to_string())),
        Err(_) => Err(AppError::Credential("Incorrect master password.".to_string())),
    }
}

/// Verifies `current_master`, re-encrypts every stored server password with a new
/// random salt/key derived from `new_master`, and updates the verifier atomically.
pub fn change_master(
    conn: &Connection,
    current_master: &str,
    new_master: &str,
) -> AppResult<CredentialStore> {
    if new_master.len() < 8 {
        return Err(AppError::Credential(
            "New master password must be at least 8 characters.".to_string(),
        ));
    }
    let old_store = unlock(conn, current_master)?;

    // Collect and decrypt all existing server credentials using the old key.
    let mut decrypted: Vec<(String, String)> = Vec::new();
    {
        let mut stmt = conn.prepare(
            "SELECT id, credential_blob, credential_nonce FROM servers
             WHERE credential_blob IS NOT NULL AND credential_nonce IS NOT NULL",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, Vec<u8>>(2)?,
            ))
        })?;
        for row in rows {
            let (id, blob, nonce) = row?;
            let plain = old_store.decrypt_credential(&blob, &nonce)?;
            decrypted.push((id, plain));
        }
    }

    let new_salt = encryption::generate_salt()?;
    let new_key = encryption::derive_key(new_master, &new_salt)?;
    let new_store = CredentialStore { key: new_key };
    let (new_verifier_ct, new_verifier_nonce) =
        encryption::encrypt(&new_store.key, encryption::VERIFIER_MARKER)?;
    let ts = now_iso();

    let tx = conn.unchecked_transaction()?;
    for (id, mut plain) in decrypted {
        let (ct, nonce) = new_store.encrypt_credential(&plain)?;
        zeroize::Zeroize::zeroize(&mut plain);
        tx.execute(
            "UPDATE servers SET credential_blob=?2, credential_nonce=?3, updated_at=?4 WHERE id=?1",
            params![id, ct, nonce, ts],
        )?;
    }
    tx.execute(
        "UPDATE credential_meta
         SET verifier_salt=?1, verifier_nonce=?2, verifier_ciphertext=?3, updated_at=?4
         WHERE id=1",
        params![
            new_salt.as_slice(),
            new_verifier_nonce.as_slice(),
            new_verifier_ct,
            ts
        ],
    )?;
    tx.commit()?;
    Ok(new_store)
}

impl CredentialStore {
    pub fn encrypt_credential(&self, plaintext: &str) -> AppResult<(Vec<u8>, Vec<u8>)> {
        let (ciphertext, nonce) = encryption::encrypt(&self.key, plaintext.as_bytes())?;
        Ok((ciphertext, nonce.to_vec()))
    }

    pub fn decrypt_credential(&self, blob: &[u8], nonce: &[u8]) -> AppResult<String> {
        let plain = encryption::decrypt(&self.key, blob, nonce)?;
        String::from_utf8(plain)
            .map_err(|_| AppError::Credential("Encrypted credential is invalid.".to_string()))
    }

    pub fn decrypt_for_server(&self, conn: &Connection, server_id: &str) -> AppResult<Option<String>> {
        let Some((blob, nonce)) = get_credential(conn, server_id)? else {
            return Ok(None);
        };
        Ok(Some(self.decrypt_credential(&blob, &nonce)?))
    }
}

pub fn get_credential(conn: &Connection, server_id: &str) -> AppResult<Option<(Vec<u8>, Vec<u8>)>> {
    let mut stmt = conn.prepare(
        "SELECT credential_blob, credential_nonce FROM servers WHERE id=?1",
    )?;
    let mut rows = stmt.query(params![server_id])?;
    if let Some(row) = rows.next()? {
        let blob: Option<Vec<u8>> = row.get(0)?;
        let nonce: Option<Vec<u8>> = row.get(1)?;
        Ok(blob.zip(nonce))
    } else {
        Ok(None)
    }
}

pub fn has_credential(conn: &Connection, server_id: &str) -> AppResult<bool> {
    Ok(get_credential(conn, server_id)?.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::server::Server;
    use crate::storage::server_repository;
    use std::fs;
    use uuid::Uuid;

    fn mem_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/0002_credential_store.sql"))
            .unwrap();
        conn
    }

    #[test]
    fn setup_unlock_and_wrong_master() {
        let conn = mem_db();
        assert!(!is_initialized(&conn).unwrap());
        let store = setup(&conn, "correct-master").unwrap();
        assert!(is_initialized(&conn).unwrap());
        assert!(unlock(&conn, "wrong-master").is_err());
        assert!(unlock(&conn, "correct-master").is_ok());

        let server = Server::new("RHEL-01".into(), "10.10.10.1".into(), 22, "admin".into(), String::new());
        let (blob, nonce) = store.encrypt_credential("super-secret-ssh").unwrap();
        server_repository::upsert(&conn, &server, Some(&blob), Some(&nonce)).unwrap();

        assert_eq!(
            store.decrypt_for_server(&conn, &server.id).unwrap(),
            Some("super-secret-ssh".to_string())
        );
    }

    #[test]
    fn corrupted_credential_is_rejected() {
        let conn = mem_db();
        let store = setup(&conn, "correct-master").unwrap();
        let server = Server::new("RHEL-01".into(), "10.10.10.1".into(), 22, "admin".into(), String::new());
        let (mut blob, nonce) = store.encrypt_credential("secret").unwrap();
        blob[0] ^= 0xff;
        server_repository::upsert(&conn, &server, Some(&blob), Some(&nonce)).unwrap();
        assert!(store.decrypt_for_server(&conn, &server.id).is_err());
    }

    #[test]
    fn portable_database_unlocks_on_new_path() {
        let path1 = std::env::temp_dir().join(format!("rim-security-{}.db", Uuid::new_v4()));
        let path2 = std::env::temp_dir().join(format!("rim-security-{}.db", Uuid::new_v4()));
        {
            let conn = Connection::open(&path1).unwrap();
            conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
            conn.execute_batch(include_str!("../../migrations/0001_initial.sql"))
                .unwrap();
            conn.execute_batch(include_str!("../../migrations/0002_credential_store.sql"))
                .unwrap();
            let store = setup(&conn, "portable-master").unwrap();
            let server = Server::new("RHEL-01".into(), "10.10.10.1".into(), 22, "admin".into(), String::new());
            let (blob, nonce) = store.encrypt_credential("portable-secret").unwrap();
            server_repository::upsert(&conn, &server, Some(&blob), Some(&nonce)).unwrap();
        }
        fs::copy(&path1, &path2).unwrap();
        {
            let conn = Connection::open(&path2).unwrap();
            conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
            let store = unlock(&conn, "portable-master").unwrap();
            let server_id: String = conn
                .query_row("SELECT id FROM servers LIMIT 1", [], |r| r.get(0))
                .unwrap();
            assert_eq!(
                store.decrypt_for_server(&conn, &server_id).unwrap(),
                Some("portable-secret".to_string())
            );
            assert!(unlock(&conn, "other-master").is_err());
        }
        let _ = fs::remove_file(&path1);
        let _ = fs::remove_file(&path2);
    }
}
