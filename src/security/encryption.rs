use crate::domain::errors::{AppError, AppResult};

pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 12;
pub const KEY_LEN: usize = 32;
pub const VERIFIER_MARKER: &[u8] = b"RIM-CREDENTIAL-STORE-V1";

pub fn generate_salt() -> AppResult<[u8; SALT_LEN]> {
    let mut salt = [0u8; SALT_LEN];
    fill_random(&mut salt)?;
    Ok(salt)
}

pub fn generate_nonce() -> AppResult<[u8; NONCE_LEN]> {
    let mut nonce = [0u8; NONCE_LEN];
    fill_random(&mut nonce)?;
    Ok(nonce)
}

fn fill_random(buf: &mut [u8]) -> AppResult<()> {
    getrandom::fill(buf)
        .map_err(|err| AppError::Credential(format!("Failed to generate random bytes: {err}")))
}

pub fn derive_key(master: &str, salt: &[u8]) -> AppResult<[u8; KEY_LEN]> {
    let params = argon2::Params::new(19_456, 2, 1, Some(KEY_LEN))
        .map_err(|err| AppError::Credential(format!("Invalid Argon2id parameters: {err}")))?;
    let argon2 = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut key = [0u8; KEY_LEN];
    argon2
        .hash_password_into(master.as_bytes(), salt, &mut key)
        .map_err(|err| AppError::Credential(format!("Key derivation failed: {err}")))?;
    Ok(key)
}

pub fn encrypt(key: &[u8; KEY_LEN], plaintext: &[u8]) -> AppResult<(Vec<u8>, [u8; NONCE_LEN])> {
    use aes_gcm::aead::consts::U12;
    use aes_gcm::aead::{Aead, KeyInit, Payload};
    use aes_gcm::{Aes256Gcm, Nonce};

    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|err| AppError::Credential(format!("AES-GCM initialization failed: {err}")))?;
    let nonce = generate_nonce()?;
    let nonce_array: &Nonce<U12> = (&nonce[..])
        .try_into()
        .map_err(|_| AppError::Credential("Invalid credential nonce.".to_string()))?;
    let ciphertext = cipher
        .encrypt(
            nonce_array,
            Payload {
                msg: plaintext,
                aad: b"",
            },
        )
        .map_err(|_| AppError::Credential("Credential encryption failed.".to_string()))?;
    Ok((ciphertext, nonce))
}

pub fn decrypt(
    key: &[u8; KEY_LEN],
    ciphertext: &[u8],
    nonce: &[u8],
) -> AppResult<Vec<u8>> {
    use aes_gcm::aead::consts::U12;
    use aes_gcm::aead::{Aead, KeyInit, Payload};
    use aes_gcm::{Aes256Gcm, Nonce};

    if nonce.len() != NONCE_LEN {
        return Err(AppError::Credential("Invalid credential nonce.".to_string()));
    }
    let nonce_array: &Nonce<U12> = nonce
        .try_into()
        .map_err(|_| AppError::Credential("Invalid credential nonce.".to_string()))?;
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|err| AppError::Credential(format!("AES-GCM initialization failed: {err}")))?;
    cipher
        .decrypt(
            nonce_array,
            Payload {
                msg: ciphertext,
                aad: b"",
            },
        )
        .map_err(|_| AppError::Credential("Encrypted credential is corrupted.".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_unique_nonces() {
        let salt = generate_salt().unwrap();
        let key = derive_key("master-secret-123", &salt).unwrap();
        let (ct1, n1) = encrypt(&key, b"ssh-password").unwrap();
        let (ct2, n2) = encrypt(&key, b"ssh-password").unwrap();
        assert_ne!(n1, n2);
        assert_ne!(ct1, ct2);
        assert_eq!(decrypt(&key, &ct1, &n1).unwrap(), b"ssh-password");
        assert_eq!(decrypt(&key, &ct2, &n2).unwrap(), b"ssh-password");
    }

    #[test]
    fn wrong_key_or_tampered_ciphertext_is_rejected() {
        let salt = generate_salt().unwrap();
        let key = derive_key("master-secret-123", &salt).unwrap();
        let other = derive_key("master-secret-124", &salt).unwrap();
        let (mut ct, nonce) = encrypt(&key, b"ssh-password").unwrap();
        assert!(decrypt(&other, &ct, &nonce).is_err());
        ct[0] ^= 0x01;
        assert!(decrypt(&key, &ct, &nonce).is_err());
    }
}
