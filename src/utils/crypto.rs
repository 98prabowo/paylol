use argon2::{
    Argon2,
    password_hash::rand_core::{OsRng, RngCore},
};
use base64::{Engine, engine::general_purpose};
use subtle::ConstantTimeEq;

use crate::utils::Result;

const SALT_LENGTH: usize = 16;
const HASH_LENGTH: usize = 32;

#[derive(Debug, Clone)]
pub struct HashManager {
    hasher: Argon2<'static>,
}

impl HashManager {
    pub fn new() -> Self {
        Self {
            hasher: Argon2::default(),
        }
    }

    pub fn hash(&self, input: &str) -> Result<String> {
        let mut salt = [0u8; SALT_LENGTH];
        OsRng.fill_bytes(&mut salt);

        let mut hash = [0u8; HASH_LENGTH];
        self.hasher
            .hash_password_into(input.as_bytes(), &salt, &mut hash)?;

        let salt_b64 = general_purpose::STANDARD.encode(salt);
        let hash_b64 = general_purpose::STANDARD.encode(hash);

        Ok(format!("{salt_b64}:{hash_b64}"))
    }

    pub fn verify(&self, input: &str, stored_hash: &str) -> Result<bool> {
        let parts: Vec<&str> = stored_hash.split(":").collect();
        let (Some(salt), Some(stored_hash)) = (parts.first(), parts.get(1)) else {
            return Ok(false);
        };

        let salt = general_purpose::STANDARD.decode(salt)?;
        let expected_hash = general_purpose::STANDARD.decode(stored_hash)?;

        let mut actual_hash = [0u8; HASH_LENGTH];
        self.hasher
            .hash_password_into(input.as_bytes(), &salt, &mut actual_hash)?;

        Ok(expected_hash.ct_eq(&actual_hash).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_hash_verify() {
        let hasher = HashManager::new();
        let password = "myS3cret!";
        let hash = hasher.hash(password).expect("hash should succeed");

        // correct password
        assert!(hasher.verify(password, &hash).unwrap());

        // wrong password
        assert!(!hasher.verify("wrong", &hash).unwrap());
    }
}
