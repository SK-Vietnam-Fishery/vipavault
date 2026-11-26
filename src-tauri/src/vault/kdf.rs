use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::{Zeroize, Zeroizing};

use super::error::VaultError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KdfParams {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl KdfParams {
    /// Spec §3: 64 MiB, 3 iterations. Parallelism is unspecified; 1 keeps the cost on one core.
    pub fn production() -> Self {
        Self {
            memory_kib: 64 * 1024,
            iterations: 3,
            parallelism: 1,
        }
    }

    #[cfg(test)]
    pub fn fast() -> Self {
        Self {
            memory_kib: 8192,
            iterations: 1,
            parallelism: 1,
        }
    }
}

#[derive(Zeroize)]
pub struct DerivedKey(pub [u8; 32]);

impl DerivedKey {
    pub fn derive(password: &str, salt: &[u8], params: KdfParams) -> Result<Self, VaultError> {
        if password.is_empty() {
            return Err(VaultError::EmptyPassword);
        }
        if salt.len() != 32 || params.memory_kib == 0 || params.iterations == 0 || params.parallelism == 0
        {
            return Err(VaultError::Kdf);
        }
        let argon_params = Params::new(
            params.memory_kib,
            params.iterations,
            params.parallelism,
            Some(32),
        )
        .map_err(|_| VaultError::Kdf)?;
        let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params);
        let mut key = [0u8; 32];
        argon
            .hash_password_into(password.as_bytes(), salt, &mut key)
            .map_err(|_| VaultError::Kdf)?;
        Ok(Self(key))
    }
}

pub fn random_salt() -> Result<[u8; 32], VaultError> {
    let mut salt = [0u8; 32];
    getrandom::getrandom(&mut salt).map_err(|_| VaultError::Kdf)?;
    Ok(salt)
}

pub fn encode_hex(bytes: &[u8]) -> Zeroizing<String> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    Zeroizing::new(out)
}
