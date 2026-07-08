//! 加密模块
//!
//! 账号密码使用 AES-256-GCM + Argon2id 主密码加密。
//! 主密码本身不存储，需要用户每次启动时输入（或缓存于系统密钥链）。

use aes_gcm::{Aes256Gcm, Key, Nonce};
use aes_gcm::aead::{Aead, KeyInit};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::password_hash::rand_core::OsRng;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use crate::error::{CoreError, Result};

/// 主密码哈希（用于验证主密码正确性）
pub fn hash_master_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| CoreError::Crypto(format!("Argon2 hash failed: {}", e)))?;
    Ok(hash.to_string())
}

/// 验证主密码
pub fn verify_master_password(password: &str, hash: &str) -> Result<bool> {
    let hash = PasswordHash::new(hash)
        .map_err(|e| CoreError::Crypto(format!("Invalid hash: {}", e)))?;
    let argon2 = Argon2::default();
    Ok(argon2.verify_password(password.as_bytes(), &hash).is_ok())
}

/// 用主密码派生 AES 密钥
fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32]> {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    hasher.update(salt);
    let result = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&result);
    Ok(key)
}

/// AES-256-GCM 加密
/// 返回 base64( salt + nonce + ciphertext )
pub fn encrypt_data(plaintext: &str, master_password: &str) -> Result<String> {
    let salt: [u8; 16] = rand::random();
    let nonce_bytes: [u8; 12] = rand::random();
    
    let key = derive_key(master_password, &salt)?;
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| CoreError::Crypto(format!("Encrypt failed: {}", e)))?;
    
    let mut result = Vec::new();
    result.extend_from_slice(&salt);
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&ciphertext);
    
    Ok(STANDARD.encode(&result))
}

/// AES-256-GCM 解密
pub fn decrypt_data(encrypted: &str, master_password: &str) -> Result<String> {
    let data = STANDARD
        .decode(encrypted)
        .map_err(|e| CoreError::Crypto(format!("Base64 decode failed: {}", e)))?;
    
    if data.len() < 28 {
        return Err(CoreError::Crypto("Invalid encrypted data length".to_string()));
    }
    
    let salt = &data[0..16];
    let nonce_bytes = &data[16..28];
    let ciphertext = &data[28..];
    
    let key = derive_key(master_password, salt)?;
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let nonce = Nonce::from_slice(nonce_bytes);
    
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| CoreError::Crypto(format!("Decrypt failed: {}", e)))?;
    
    String::from_utf8(plaintext)
        .map_err(|e| CoreError::Crypto(format!("UTF-8 decode failed: {}", e)))
}

/// 计算文件 SHA-1（用于秒传）
pub fn sha1_file(path: &std::path::Path) -> Result<String> {
    use sha1::{Sha1, Digest};
    use std::io::Read;
    
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 8192];
    
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 { break; }
        hasher.update(&buffer[..n]);
    }
    
    Ok(hex::encode(hasher.finalize()))
}

/// 计算文件 MD5（用于分片校验）
pub fn md5_chunk(data: &[u8]) -> String {
    use md5::{Md5, Digest};
    let mut hasher = Md5::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

/// 计算文件 SHA-256（用于完整性校验）
pub fn sha256_file(path: &std::path::Path) -> Result<String> {
    use sha2::{Sha256, Digest};
    use std::io::Read;
    
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 { break; }
        hasher.update(&buffer[..n]);
    }
    
    Ok(hex::encode(hasher.finalize()))
}

/// 生成随机 UUID v4
pub fn gen_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}
