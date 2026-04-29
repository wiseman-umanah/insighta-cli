use base64::Engine;
use rand::RngCore;
use sha2::{Digest, Sha256};

#[allow(dead_code)]
const BASE64_ENGINE: base64::engine::general_purpose::GeneralPurpose =
    base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// Generates a cryptographically secure code verifier (128 characters)
#[allow(dead_code)]
pub fn generate_code_verifier() -> String {
    let mut rng = rand::thread_rng();
    let mut bytes = vec![0u8; 96]; // 96 bytes = 128 characters in base64
    rng.fill_bytes(&mut bytes);
    BASE64_ENGINE.encode(&bytes)
}

/// Generates code challenge from code verifier using SHA-256
#[allow(dead_code)]
pub fn generate_code_challenge(code_verifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(code_verifier.as_bytes());
    let hash = hasher.finalize();
    BASE64_ENGINE.encode(hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pkce_generation() {
        let verifier = generate_code_verifier();
        assert_eq!(verifier.len(), 128);

        let challenge = generate_code_challenge(&verifier);
        assert!(!challenge.is_empty());
    }
}
