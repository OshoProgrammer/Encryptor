# Encryptor

![Rust](https://img.shields.io/badge/language-Rust-orange.svg)
![Crates.io](https://img.shields.io/crates/v/encryptor.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)

A lightweight and secure Rust library for **AES-256-GCM encryption and decryption**.

---

## Overview

Encryptor provides simple, authenticated symmetric encryption using the widely trusted AES-256-GCM algorithm. It automatically manages nonce generation, combines nonce and ciphertext seamlessly, and offers clear error handling for robust cryptographic workflows.

This library is ideal for:

- Secure message encryption in chat applications
- Data encryption in cryptocurrency wallets
- Any Rust projects requiring authenticated encryption

---

## Features

- **AES-256-GCM encryption:** Industry-standard authenticated encryption.
- **Automatic nonce generation:** Generates a secure random nonce for every encryption.
- **Combined output:** Nonce prepended to ciphertext for easy storage and transmission.
- **Clear error handling:** Custom error types with meaningful messages.
- **Simple API:** Minimal and ergonomic Rust functions for encryption and decryption.
- **Tested:** Includes unit tests to verify correctness and error cases.

---

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
encryptor = { path = "./encryptor" }

(Replace the path with the appropriate crate source or publish to crates.io later.)
Usage Example

use encryptor::crypto::{encrypt, decrypt};
use base64::{engine::general_purpose, Engine as _};

fn main() {
    // 32-byte encryption key (must be secret and random in production!)
    let key = [0u8; 32];

    let plaintext = b"Hello, encryptor!";

    // Encrypt the data
    let encrypted = encrypt(&key, plaintext).expect("Encryption failed");

    // Encode encrypted data to base64 for safe display/storage
    let encrypted_b64 = general_purpose::STANDARD.encode(&encrypted);
    println!("Encrypted (base64): {}", encrypted_b64);

    // Decode from base64 and decrypt
    let encrypted_bytes = general_purpose::STANDARD.decode(&encrypted_b64).expect("Base64 decode failed");
    let decrypted = decrypt(&key, &encrypted_bytes).expect("Decryption failed");

    println!("Decrypted text: {}", String::from_utf8_lossy(&decrypted));
}

API
encrypt(key_bytes: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, EncryptorError>

Encrypts the plaintext using the 32-byte key. Returns a vector containing the nonce followed by the ciphertext.

    Returns an error if the key length is invalid or encryption fails.

decrypt(key_bytes: &[u8], ciphertext_and_nonce: &[u8]) -> Result<Vec<u8>, EncryptorError>

Decrypts the combined nonce + ciphertext. Returns the original plaintext.

    Returns an error if the key length is invalid, ciphertext is too short, or authentication fails.

Error Handling

The library returns an EncryptorError enum for errors such as:

    InvalidKeyLength — when the key is not exactly 32 bytes.

    EncryptionFailed — encryption operation failure.

    DecryptionFailed — decryption/authentication failure.


Contribution

Contributions, bug reports, and feature requests are welcome! Please open an issue or submit a pull request.
License

This project is licensed under the MIT License. See the LICENSE file for details.
Acknowledgments

    Built using the aes-gcm Rust crate.

    Inspired by best practices in cryptographic engineering.