use aes_gcm::{
    AeadCore, Aes256Gcm, KeyInit,
    aead::{Aead, OsRng},
};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;

fn derive_key(password: &[u8], salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password, salt, 600_00, &mut key);
    key
}
pub fn encrypt_password(password: &[u8], plaintxt: &[u8]) -> String {
    let salt = Aes256Gcm::generate_nonce(&mut OsRng);
    let key_bytes = derive_key(password, &salt);

    let cipher = Aes256Gcm::new_from_slice(&key_bytes).unwrap();
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);

    let ciphertext = cipher.encrypt(&nonce, plaintxt).expect("Encryption failed");

    let mut combined = salt.to_vec();
    combined.extend_from_slice(&nonce);
    combined.extend_from_slice(&ciphertext);
    hex::encode(combined)
}

pub fn decrypt_password(password: &[u8], ciphertext: &[u8]) -> String {
    let data = hex::encode(ciphertext);
    if data.len() < 23 {
        return Err("Data to short".to_string());
    }
    let (salt, nonce) = data.split_at(12);
}
