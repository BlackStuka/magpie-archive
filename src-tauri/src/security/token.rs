use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::RngCore;
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

use super::{Fingerprint, TrustDecision};

pub const TOKEN_IDLE_TIMEOUT: Duration = Duration::from_secs(10 * 60);

#[derive(Default)]
pub struct TokenRegistry {
    tokens: Mutex<HashMap<[u8; 32], TokenRecord>>,
}

impl TokenRegistry {
    pub fn issue(
        &self,
        transfer_id: Uuid,
        peer: &Fingerprint,
        trust: TrustDecision,
    ) -> Result<String, TokenError> {
        match trust {
            TrustDecision::Trusted => {}
            TrustDecision::Unknown => return Err(TokenError::UntrustedPeer),
            TrustDecision::IdentityChanged => return Err(TokenError::IdentityChanged),
        }
        self.issue_at(transfer_id, peer, Instant::now())
    }

    pub fn verify(
        &self,
        token: &str,
        transfer_id: Uuid,
        peer: &Fingerprint,
    ) -> Result<(), TokenError> {
        self.verify_at(token, transfer_id, peer, Instant::now())
    }

    pub fn revoke(&self, token: &str) -> Result<(), TokenError> {
        let mut tokens = self.tokens.lock().map_err(|_| TokenError::Unavailable)?;
        if let Some(record) = tokens.get_mut(&token_hash(token)) {
            record.revoked = true;
        }
        Ok(())
    }

    fn issue_at(
        &self,
        transfer_id: Uuid,
        peer: &Fingerprint,
        now: Instant,
    ) -> Result<String, TokenError> {
        let mut secret = [0u8; 32];
        rand::rng().fill_bytes(&mut secret);
        let token = URL_SAFE_NO_PAD.encode(secret);
        let record = TokenRecord {
            transfer_id,
            peer: peer.clone(),
            last_activity: now,
            revoked: false,
        };
        self.tokens
            .lock()
            .map_err(|_| TokenError::Unavailable)?
            .insert(token_hash(&token), record);
        Ok(token)
    }

    fn verify_at(
        &self,
        token: &str,
        transfer_id: Uuid,
        peer: &Fingerprint,
        now: Instant,
    ) -> Result<(), TokenError> {
        let mut tokens = self.tokens.lock().map_err(|_| TokenError::Unavailable)?;
        let record = tokens
            .get_mut(&token_hash(token))
            .ok_or(TokenError::Invalid)?;
        if record.revoked {
            return Err(TokenError::Revoked);
        }
        if record.transfer_id != transfer_id || &record.peer != peer {
            return Err(TokenError::BindingMismatch);
        }
        if now.saturating_duration_since(record.last_activity) > TOKEN_IDLE_TIMEOUT {
            record.revoked = true;
            return Err(TokenError::Expired);
        }
        record.last_activity = now;
        Ok(())
    }
}

struct TokenRecord {
    transfer_id: Uuid,
    peer: Fingerprint,
    last_activity: Instant,
    revoked: bool,
}

fn token_hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TokenError {
    #[error("token registry is unavailable")]
    Unavailable,
    #[error("peer must be confirmed before an upload token can be issued")]
    UntrustedPeer,
    #[error("known peer presented a different certificate fingerprint")]
    IdentityChanged,
    #[error("token is invalid")]
    Invalid,
    #[error("token is expired")]
    Expired,
    #[error("token is revoked")]
    Revoked,
    #[error("token does not belong to this transfer and certificate")]
    BindingMismatch,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_tokens_to_transfer_and_certificate() {
        let registry = TokenRegistry::default();
        let transfer = Uuid::new_v4();
        let peer = "00".repeat(32).parse::<Fingerprint>().expect("valid");
        let other_peer = "11".repeat(32).parse::<Fingerprint>().expect("valid");
        let token = registry
            .issue(transfer, &peer, TrustDecision::Trusted)
            .expect("token");

        assert!(registry.verify(&token, transfer, &peer).is_ok());
        assert_eq!(
            registry.verify(&token, Uuid::new_v4(), &peer),
            Err(TokenError::BindingMismatch),
        );
        assert_eq!(
            registry.verify(&token, transfer, &other_peer),
            Err(TokenError::BindingMismatch),
        );
    }

    #[test]
    fn expires_and_revokes_tokens() {
        let registry = TokenRegistry::default();
        let transfer = Uuid::new_v4();
        let peer = "00".repeat(32).parse::<Fingerprint>().expect("valid");
        let issued_at = Instant::now();
        let token = registry
            .issue_at(transfer, &peer, issued_at)
            .expect("token");

        assert_eq!(
            registry.verify_at(
                &token,
                transfer,
                &peer,
                issued_at + TOKEN_IDLE_TIMEOUT + Duration::from_millis(1),
            ),
            Err(TokenError::Expired),
        );
        assert_eq!(
            registry.verify(&token, transfer, &peer),
            Err(TokenError::Revoked),
        );
    }

    #[test]
    fn rejects_unconfirmed_peers_and_replayed_tokens() {
        let registry = TokenRegistry::default();
        let transfer = Uuid::new_v4();
        let peer = "33".repeat(32).parse::<Fingerprint>().expect("valid");

        assert_eq!(
            registry.issue(transfer, &peer, TrustDecision::Unknown),
            Err(TokenError::UntrustedPeer),
        );
        assert_eq!(
            registry.issue(transfer, &peer, TrustDecision::IdentityChanged),
            Err(TokenError::IdentityChanged),
        );

        let token = registry
            .issue(transfer, &peer, TrustDecision::Trusted)
            .expect("trusted token");
        registry.revoke(&token).expect("revoke token");
        assert_eq!(
            registry.verify(&token, transfer, &peer),
            Err(TokenError::Revoked),
        );
    }
}
