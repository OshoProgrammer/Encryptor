use rand::{RngCore, rngs::OsRng};

pub fn generate_key() -> [u8; 32] {
    let mut key = [0u8; 32]; // 256-bit key for AES-256
    OsRng.fill_bytes(&mut key);
    key
}
