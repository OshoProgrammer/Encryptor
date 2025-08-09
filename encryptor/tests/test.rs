use encryptor::crypto::{encrypt, decrypt};

#[test]
fn test_encrypt_decrypt() {
    let key = [0u8; 32];
    let plaintext = b"Test message for encryption";

    let encrypted = encrypt(&key, plaintext).expect("Encryption failed");
    assert_ne!(encrypted, plaintext);

    let decrypted = decrypt(&key, &encrypted).expect("Decryption failed");
    assert_eq!(decrypted, plaintext);
}

#[test]
fn test_invalid_key_length() {
    let short_key = [0u8; 16];
    let plaintext = b"Test";

    let result = encrypt(&short_key, plaintext);
    assert!(result.is_err());
}

#[test]
fn test_tampered_ciphertext() {
    let key = [0u8; 32];
    let plaintext = b"Some secret data";

    let mut encrypted = encrypt(&key, plaintext).expect("Encryption failed");
    // Tamper with ciphertext
    encrypted[20] ^= 0xff;

    let result = decrypt(&key, &encrypted);
    assert!(result.is_err());
}