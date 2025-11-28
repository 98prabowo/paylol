use base64::{engine::general_purpose, Engine};
use rand::{distr::Alphanumeric, rng, Rng};

pub fn generate_nonce(len: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

pub fn generate_random_token(length: usize) -> String {
    let mut rng = rng();
    let bytes: Vec<u8> = (0..length).map(|_| rng.random::<u8>()).collect();
    general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}
