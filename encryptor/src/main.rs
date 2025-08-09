use encryptor::{generate_key, encrypt, decrypt};

fn main() {
    let key = generate_key();
    let message = b"Hello, encryptor!";

    let encrypted = encrypt(&key, message).expect("Encryption failed");
    println!("Encrypted (base64): {}", base64::encode(&encrypted));

    let decrypted = decrypt(&key, &encrypted).expect("Decryption failed");
    println!("Decrypted: {}", String::from_utf8_lossy(&decrypted));
}
