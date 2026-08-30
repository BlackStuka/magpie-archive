use std::{fmt, str::FromStr};

use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    pub fn from_certificate_der(certificate_der: &[u8]) -> Self {
        Self(Sha256::digest(certificate_der).into())
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        let mut value = String::with_capacity(64);
        for byte in self.0 {
            use std::fmt::Write;
            let _ = write!(value, "{byte:02x}");
        }
        value
    }
}

impl fmt::Debug for Fingerprint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Fingerprint")
            .field(&self.to_hex())
            .finish()
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_hex())
    }
}

impl FromStr for Fingerprint {
    type Err = FingerprintError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.len() != 64 {
            return Err(FingerprintError::InvalidLength);
        }

        let mut bytes = [0u8; 32];
        let (pairs, remainder) = value.as_bytes().as_chunks::<2>();
        debug_assert!(remainder.is_empty());
        for (index, pair) in pairs.iter().enumerate() {
            bytes[index] = decode_nibble(pair[0])?
                .checked_mul(16)
                .and_then(|high| high.checked_add(decode_nibble(pair[1]).ok()?))
                .ok_or(FingerprintError::InvalidHex)?;
        }

        Ok(Self(bytes))
    }
}

fn decode_nibble(value: u8) -> Result<u8, FingerprintError> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        _ => Err(FingerprintError::InvalidHex),
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FingerprintError {
    #[error("fingerprint must contain exactly 64 hexadecimal characters")]
    InvalidLength,
    #[error("fingerprint must use lowercase hexadecimal characters")]
    InvalidHex,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_lowercase_hex() {
        let value = "0123456789abcdef".repeat(4);
        let fingerprint = value.parse::<Fingerprint>().expect("valid fingerprint");

        assert_eq!(fingerprint.to_string(), value);
    }

    #[test]
    fn rejects_uppercase_and_wrong_lengths() {
        assert_eq!(
            "AB".repeat(32).parse::<Fingerprint>(),
            Err(FingerprintError::InvalidHex),
        );
        assert_eq!(
            "00".repeat(31).parse::<Fingerprint>(),
            Err(FingerprintError::InvalidLength),
        );
    }
}
