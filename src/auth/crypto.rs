use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD},
};
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},
    rand::{SecureRandom, SystemRandom},
};

use crate::error::{ApiError, ApiResult};

pub struct EncryptedToken {
    pub ciphertext: String,
    pub iv: String,
    pub tag: String,
}

pub fn encrypt_token(token: &str, configured_key: &str) -> ApiResult<EncryptedToken> {
    let key = encryption_key(configured_key)?;
    let iv = random_bytes::<12>()?;
    let mut ciphertext = token.as_bytes().to_vec();
    let tag = key
        .seal_in_place_separate_tag(
            Nonce::assume_unique_for_key(iv),
            Aad::empty(),
            &mut ciphertext,
        )
        .map_err(|_| crypto_error())?;

    Ok(EncryptedToken {
        ciphertext: URL_SAFE_NO_PAD.encode(ciphertext),
        iv: URL_SAFE_NO_PAD.encode(iv),
        tag: URL_SAFE_NO_PAD.encode(tag),
    })
}

pub fn decrypt_token(
    ciphertext: &str,
    iv: &str,
    tag: &str,
    configured_key: &str,
) -> ApiResult<String> {
    let key = encryption_key(configured_key)?;
    let iv = decode_base64(iv)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(crypto_error)?;
    let tag = decode_base64(tag)
        .filter(|tag| tag.len() == AES_256_GCM.tag_len())
        .ok_or_else(crypto_error)?;
    let mut buffer = decode_base64(ciphertext).ok_or_else(crypto_error)?;
    buffer.extend_from_slice(&tag);
    let plaintext = key
        .open_in_place(Nonce::assume_unique_for_key(iv), Aad::empty(), &mut buffer)
        .map_err(|_| crypto_error())?;
    String::from_utf8(plaintext.to_vec()).map_err(|_| crypto_error())
}

fn encryption_key(value: &str) -> ApiResult<LessSafeKey> {
    let key = if value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        hex::decode(value).ok()
    } else {
        decode_base64(value)
    };
    let key = key
        .and_then(|bytes| UnboundKey::new(&AES_256_GCM, &bytes).ok())
        .ok_or_else(|| {
            tracing::error!("VINAPHONE_TOKEN_ENCRYPTION_KEY must encode exactly 32 bytes");
            crypto_error()
        })?;
    Ok(LessSafeKey::new(key))
}

fn decode_base64(value: &str) -> Option<Vec<u8>> {
    let compact: String = value
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    [&URL_SAFE_NO_PAD, &URL_SAFE, &STANDARD_NO_PAD, &STANDARD]
        .iter()
        .find_map(|encoding| encoding.decode(&compact).ok())
}

fn random_bytes<const N: usize>() -> ApiResult<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| crypto_error())?;
    Ok(bytes)
}

pub fn hash_password(password: &str) -> ApiResult<String> {
    let salt = random_bytes::<16>()?;
    let derived = derive_password(password, &salt)?;
    Ok(format!(
        "scrypt${}${}",
        URL_SAFE_NO_PAD.encode(salt),
        URL_SAFE_NO_PAD.encode(derived)
    ))
}

fn derive_password(password: &str, salt: &[u8]) -> ApiResult<[u8; 64]> {
    // Node.js crypto.scrypt defaults to N=16384 (2^14), r=8, p=1.
    let params = scrypt::Params::new(14, 8, 1, 64).map_err(|_| crypto_error())?;
    let mut derived = [0; 64];
    scrypt::scrypt(password.as_bytes(), salt, &params, &mut derived).map_err(|_| crypto_error())?;
    Ok(derived)
}

fn crypto_error() -> ApiError {
    ApiError::internal("Authentication service misconfigured")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decrypts_existing_node_aes_gcm_format_and_rejects_bad_tag() {
        let key = "11".repeat(32);
        let token = decrypt_token(
            "cZ5_PbW9-nKRULVZJostRA",
            "IiIiIiIiIiIiIiIi",
            "u3_hZq1Vl2qvrarWlS717Q",
            &key,
        );
        assert_eq!(token.unwrap(), "fixture-token-đ");
        assert!(
            decrypt_token(
                "cZ5_PbW9-nKRULVZJostRA",
                "IiIiIiIiIiIiIiIi",
                "AAAAZq1Vl2qvrarWlS717Q",
                &key
            )
            .is_err()
        );
        let encrypted = encrypt_token("token-only-known-to-server", &key).unwrap();
        assert_eq!(
            decrypt_token(&encrypted.ciphertext, &encrypted.iv, &encrypted.tag, &key).unwrap(),
            "token-only-known-to-server",
        );
    }

    #[test]
    fn uses_node_scrypt_parameters() {
        let derived = derive_password("fixture-password", &[51; 16]).unwrap();
        assert_eq!(
            URL_SAFE_NO_PAD.encode(derived),
            "Qvll1vPfKSTmDZJ7Hxnu_BhrcfcbHij-4BGRRYFRUrlw4uwkKknahPZk7oO-I14n_uB31BpOqZA3D_Ow4Yvgng"
        );
    }
}
