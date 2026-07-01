use std::fs;

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};
use crate::storage::DataPaths;

fn key_path(paths: &DataPaths) -> std::path::PathBuf {
    paths.root.join(".winnav-machine-key")
}

fn load_or_create_key(paths: &DataPaths) -> AppResult<[u8; 32]> {
    let p = key_path(paths);
    if p.exists() {
        let bytes = fs::read(&p).map_err(|e| AppError::msg(e.to_string()))?;
        if bytes.len() == 32 {
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            return Ok(key);
        }
    }
    let mut key = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut key);
    fs::write(&p, key).map_err(|e| AppError::msg(e.to_string()))?;
    Ok(key)
}

/// 本机密钥加密（RDP 密码等），仅可在当前配置目录解密
pub fn encrypt_secret(paths: &DataPaths, plain: &str) -> AppResult<String> {
    if plain.is_empty() {
        return Ok(String::new());
    }
    let key = load_or_create_key(paths)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| AppError::msg(e.to_string()))?;
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plain.as_bytes())
        .map_err(|e| AppError::msg(e.to_string()))?;
    let mut out = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        out,
    ))
}

pub fn decrypt_secret(paths: &DataPaths, encoded: &str) -> AppResult<String> {
    if encoded.is_empty() {
        return Ok(String::new());
    }
    let bytes = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        encoded.trim(),
    )
    .map_err(|_| AppError::msg("凭据解密失败"))?;
    if bytes.len() < 13 {
        return Err(AppError::msg("凭据数据无效"));
    }
    let (nonce_bytes, ct) = bytes.split_at(12);
    let key = load_or_create_key(paths)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| AppError::msg(e.to_string()))?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(nonce_bytes), ct)
        .map_err(|_| AppError::msg("凭据解密失败"))?;
    String::from_utf8(plaintext).map_err(|_| AppError::msg("凭据解密失败"))
}

#[allow(dead_code)]
pub fn fingerprint(_paths: &DataPaths, plain: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(plain.as_bytes());
    format!("{:x}", hasher.finalize())
}
