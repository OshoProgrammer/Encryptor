use thiserror::Error;

#[derive(Error, Debug)]
pub enum EncryptorError {
    #[error("Encryption failed")]
    EncryptionFailed,
    
    #[error("Decryption failed")]
    DecryptionFailed,
    
    #[error("Invalid key length")]
    InvalidKeyLength,
}
