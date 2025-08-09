use aes_gcm::{Aes256Gcm, Nonce, KeyInit};  // Aead trait still needed for encrypt/decrypt
use aes_gcm::aead::Aead;
use crate::errors::EncryptorError;
use crate::utils;

pub fn encrypt(key_bytes: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, EncryptorError> {
    if key_bytes.len() != 32 {
        return Err(EncryptorError::InvalidKeyLength);
    }

    // Use new_from_slice instead of manually constructing Key
    let cipher = Aes256Gcm::new_from_slice(key_bytes)
        .map_err(|_| EncryptorError::InvalidKeyLength)?;  // or EncryptionFailed if preferred

    let nonce_bytes = utils::generate_nonce();
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher.encrypt(nonce, plaintext)
        .map_err(|_| EncryptorError::EncryptionFailed)?;

    let mut encrypted = nonce_bytes.to_vec();
    encrypted.extend(ciphertext);

    Ok(encrypted)
}

pub fn decrypt(key_bytes: &[u8], ciphertext_and_nonce: &[u8]) -> Result<Vec<u8>, EncryptorError> {
    if key_bytes.len() != 32 {
        return Err(EncryptorError::InvalidKeyLength);
    }

    if ciphertext_and_nonce.len() < 12 {
        return Err(EncryptorError::DecryptionFailed);
    }

    let cipher = Aes256Gcm::new_from_slice(key_bytes)
        .map_err(|_| EncryptorError::InvalidKeyLength)?;

    let (nonce_bytes, ciphertext) = ciphertext_and_nonce.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher.decrypt(nonce, ciphertext)
        .map_err(|_| EncryptorError::DecryptionFailed)?;

    Ok(plaintext)
}
