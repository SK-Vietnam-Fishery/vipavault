use super::error::VaultError;
use super::kdf::KdfParams;

pub const HEADER_LEN: usize = 80;
const VERSION: u32 = 1;
const MAGIC: &[u8; 16] = b"VIPAVAULT\0\0\0\0\0\0\0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub salt: [u8; 32],
    pub params: KdfParams,
}

pub fn encode(header: &Header) -> [u8; HEADER_LEN] {
    let mut buf = [0u8; HEADER_LEN];
    buf[..16].copy_from_slice(MAGIC);
    buf[16..20].copy_from_slice(&VERSION.to_le_bytes());
    buf[20..52].copy_from_slice(&header.salt);
    buf[52..56].copy_from_slice(&header.params.memory_kib.to_le_bytes());
    buf[56..60].copy_from_slice(&header.params.iterations.to_le_bytes());
    buf[60..64].copy_from_slice(&header.params.parallelism.to_le_bytes());
    buf
}

pub fn decode(bytes: &[u8]) -> Result<(Header, &[u8]), VaultError> {
    if bytes.len() < HEADER_LEN || &bytes[..9] != b"VIPAVAULT" {
        return Err(VaultError::InvalidFormat);
    }
    let version = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
    if version != VERSION {
        return Err(VaultError::InvalidFormat);
    }
    let mut salt = [0u8; 32];
    salt.copy_from_slice(&bytes[20..52]);
    let memory_kib = u32::from_le_bytes(bytes[52..56].try_into().unwrap());
    let iterations = u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    let parallelism = u32::from_le_bytes(bytes[60..64].try_into().unwrap());
    if memory_kib == 0
        || memory_kib > 1024 * 1024
        || iterations == 0
        || iterations > 100
        || parallelism == 0
        || parallelism > 8
    {
        return Err(VaultError::InvalidFormat);
    }
    let payload = &bytes[HEADER_LEN..];
    if payload.is_empty() {
        return Err(VaultError::InvalidFormat);
    }
    Ok((
        Header {
            salt,
            params: KdfParams {
                memory_kib,
                iterations,
                parallelism,
            },
        },
        payload,
    ))
}

pub fn wrap(header: &Header, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(&encode(header));
    out.extend_from_slice(payload);
    out
}

pub fn looks_like_plaintext_sqlite(payload: &[u8]) -> bool {
    payload.starts_with(b"SQLite format 3\0")
}
