use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// SHA-256 hashes of publisher-side identity fields.
///
/// Normalization matches the Gravity pixel and the Python/JS SDKs:
/// email is trimmed and lowercased; phone keeps digits only.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashedIdentity {
    /// SHA-256 of the normalized email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashed_email: Option<String>,
    /// SHA-256 of the normalized phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashed_phone: Option<String>,
}

fn sha256_hex(value: &str) -> String {
    hex::encode(Sha256::digest(value.as_bytes()))
}

fn normalize_email(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_lowercase();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn normalize_phone(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

/// Hash email and/or phone for `user.hashed_email` / `user.hashed_phone`.
///
/// Raw values never need to leave the publisher process.
pub fn hash_pii(email: Option<&str>, phone: Option<&str>) -> HashedIdentity {
    HashedIdentity {
        hashed_email: email.and_then(normalize_email).map(|v| sha256_hex(&v)),
        hashed_phone: phone.and_then(normalize_phone).map(|v| sha256_hex(&v)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_normalized_email_and_phone() {
        let hashed = hash_pii(Some("  Ada@Example.COM "), Some("+1 (555) 123-4567"));
        assert_eq!(
            hashed.hashed_email.as_deref(),
            Some(sha256_hex("ada@example.com").as_str())
        );
        assert_eq!(
            hashed.hashed_phone.as_deref(),
            Some(sha256_hex("15551234567").as_str())
        );
        assert_eq!(hash_pii(Some("  "), Some("abc")), HashedIdentity::default());
    }
}
