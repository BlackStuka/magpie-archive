use sha2::{Digest, Sha256};
use thiserror::Error;

use super::Fingerprint;

const PAIRING_DOMAIN: &[u8] = b"magpie-pair-v1\0";

pub fn pair_code(
    local: &Fingerprint,
    remote: &Fingerprint,
    session_nonce: &[u8],
) -> Result<String, PairingError> {
    let nonce: &[u8; 32] = session_nonce
        .try_into()
        .map_err(|_| PairingError::InvalidNonceLength)?;
    let (low, high) = if local.as_bytes() <= remote.as_bytes() {
        (local.as_bytes(), remote.as_bytes())
    } else {
        (remote.as_bytes(), local.as_bytes())
    };

    let digest = Sha256::new()
        .chain_update(PAIRING_DOMAIN)
        .chain_update(low)
        .chain_update(high)
        .chain_update(nonce)
        .finalize();

    Ok(digest[..6]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PairingError {
    #[error("pairing session nonce must contain exactly 32 bytes")]
    InvalidNonceLength,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_code_is_order_independent_and_stable() {
        let alice = "00".repeat(32).parse::<Fingerprint>().expect("valid");
        let bob = "ff".repeat(32).parse::<Fingerprint>().expect("valid");
        let nonce = [0x42; 32];

        let first = pair_code(&alice, &bob, &nonce).expect("valid pairing input");
        let reversed = pair_code(&bob, &alice, &nonce).expect("valid pairing input");

        assert_eq!(first, reversed);
        assert_eq!(first, "f7cc00b60b6d");
    }

    #[test]
    fn rejects_short_nonces() {
        let fingerprint = "00".repeat(32).parse::<Fingerprint>().expect("valid");

        assert_eq!(
            pair_code(&fingerprint, &fingerprint, &[0; 31]),
            Err(PairingError::InvalidNonceLength),
        );
    }
}
