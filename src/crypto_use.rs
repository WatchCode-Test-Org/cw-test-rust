use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use des::cipher::BlockEncrypt;
use des::TdesEde3;
use hmac::{Hmac, Mac};
use md5::{Digest, Md5};
use rsa::RsaPrivateKey;
use sha1::Sha1;
use sha2::Sha256;

pub fn all(data: &[u8]) -> Vec<u8> {
    let mut rng = rand::thread_rng();
    let gcm = Aes256Gcm::new(&Aes256Gcm::generate_key(&mut rng)); // @cbom AES-256-GCM
    let mut out = gcm.encrypt(Nonce::from_slice(&[0u8; 12]), data).unwrap_or_default();

    let tdes = TdesEde3::new(&[7u8; 24].into()); // @cbom 3DES-ECB
    let mut block = [0u8; 8].into();
    tdes.encrypt_block(&mut block);
    out.extend(block);

    out.extend(Md5::digest(data)); // @cbom MD5
    out.extend(Sha1::digest(data)); // @cbom SHA-1
    out.extend(Sha256::digest(data)); // @cbom SHA-256

    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(data).expect("any size"); // @cbom HMAC-SHA-256
    mac.update(data);
    out.extend(mac.finalize().into_bytes());

    let key = RsaPrivateKey::new(&mut rng, 1024); // @cbom RSA-1024
    out.push(key.is_ok() as u8);
    out
}
