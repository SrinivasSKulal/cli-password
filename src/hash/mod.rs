use sha2::{Digest, Sha256};

pub fn hash_password(pass: Vec<String>) {
    let mut hasher = Sha256::new();

    for i in pass.iter() {
        hasher.update(i);
    }
    let result = hex::encode(hasher.finalize());

    println!("{:?}", result);
}
