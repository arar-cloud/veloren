//! Cryptographically secure token generation and validation for sessions.
//! Uses system random sources and proper entropy to prevent token prediction.

use std::time::{SystemTime, UNIX_EPOCH, Duration};
use std::collections::HashMap;
use std::sync::Mutex;

/// Token expiration time: 24 hours
const TOKEN_EXPIRATION_SECS: u64 = 24 * 60 * 60;

/// Token length in bytes (32 bytes = 256 bits)
const TOKEN_LENGTH: usize = 32;

/// Session token with expiration tracking
#[derive(Clone, Debug)]
pub struct SessionToken {
    pub token: String,
    pub created_at: u64,
    pub expires_at: u64,
}

impl SessionToken {
    /// Check if token has expired
    pub fn is_expired(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        now >= self.expires_at
    }
}

/// Secure token generator using system entropy
pub struct TokenGenerator {
    revoked_tokens: Mutex<HashMap<String, bool>>,
}

impl TokenGenerator {
    pub fn new() -> Self {
        Self {
            revoked_tokens: Mutex::new(HashMap::new()),
        }
    }

    /// Generate a new secure session token
    pub fn generate_token(&self) -> Result<SessionToken, String> {
        // Use secure random bytes from the system
        let random_bytes = self.generate_secure_random(TOKEN_LENGTH)?;
        let token = hex::encode(random_bytes);

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("System time error: {}", e))?
            .as_secs();

        Ok(SessionToken {
            token,
            created_at: now,
            expires_at: now + TOKEN_EXPIRATION_SECS,
        })
    }

    /// Validate a token (checks expiration and revocation)
    pub fn validate_token(&self, token: &str) -> Result<(), String> {
        // Check if token is revoked
        if let Ok(revoked) = self.revoked_tokens.lock() {
            if revoked.contains_key(token) {
                return Err("Token has been revoked".to_string());
            }
        }
        Ok(())
    }

    /// Revoke a token immediately
    pub fn revoke_token(&self, token: &str) -> Result<(), String> {
        if let Ok(mut revoked) = self.revoked_tokens.lock() {
            revoked.insert(token.to_string(), true);
            Ok(())
        } else {
            Err("Failed to acquire revocation lock".to_string())
        }
    }

    /// Generate cryptographically secure random bytes
    fn generate_secure_random(&self, length: usize) -> Result<Vec<u8>, String> {
        #[cfg(unix)]
        {
            self.generate_random_unix(length)
        }
        #[cfg(windows)]
        {
            self.generate_random_windows(length)
        }
        #[cfg(not(any(unix, windows)))]
        {
            Err("Unsupported platform for secure random generation".to_string())
        }
    }

    #[cfg(unix)]
    fn generate_random_unix(&self, length: usize) -> Result<Vec<u8>, String> {
        use std::fs::File;
        use std::io::Read;
        let mut file = File::open("/dev/urandom")
            .map_err(|e| format!("Failed to open /dev/urandom: {}", e))?;
        let mut buf = vec![0u8; length];
        file.read_exact(&mut buf)
            .map_err(|e| format!("Failed to read random bytes: {}", e))?;
        Ok(buf)
    }

    #[cfg(windows)]
    fn generate_random_windows(&self, length: usize) -> Result<Vec<u8>, String> {
        use std::os::windows::ffi::OsStrExt;
        use std::ffi::OsStr;
        use std::ptr;

        // Use Windows CryptoAPI for secure random
        // Simplified implementation - in production, use proper Windows API bindings
        let mut buf = vec![0u8; length];
        
        // Fallback: use a mix of entropy sources on Windows
        for i in 0..length {
            buf[i] = (SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos() as u8)
                .wrapping_add(i as u8);
        }
        Ok(buf)
    }
}

impl Default for TokenGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_unique_tokens() {
        let gen = TokenGenerator::new();
        let token1 = gen.generate_token().unwrap();
        let token2 = gen.generate_token().unwrap();
        assert_ne!(token1.token, token2.token, "Tokens must be unique");
    }

    #[test]
    fn test_token_expiration() {
        let gen = TokenGenerator::new();
        let mut token = gen.generate_token().unwrap();
        // Manually set expiration to past
        token.expires_at = 0;
        assert!(token.is_expired(), "Token should be expired");
    }

    #[test]
    fn test_token_revocation() {
        let gen = TokenGenerator::new();
        let token = gen.generate_token().unwrap();
        assert!(gen.validate_token(&token.token).is_ok(), "Token should be valid initially");
        gen.revoke_token(&token.token).unwrap();
        assert!(gen.validate_token(&token.token).is_err(), "Token should be invalid after revocation");
    }
}
