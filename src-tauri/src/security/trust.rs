use std::{collections::HashMap, sync::RwLock};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use super::{
    Fingerprint,
    secret_store::{SecretStore, SecretStoreError},
};

const TRUST_SLOT: &str = "trusted-devices-v1";

pub struct TrustStore<'a> {
    secret_store: &'a dyn SecretStore,
    devices: RwLock<HashMap<Uuid, TrustedDevice>>,
}

impl<'a> TrustStore<'a> {
    pub fn load(secret_store: &'a dyn SecretStore) -> Result<Self, TrustError> {
        let devices = match secret_store.get(TRUST_SLOT)? {
            Some(encoded) => {
                let records: Vec<TrustedDevice> = serde_json::from_slice(&encoded)?;
                records
                    .into_iter()
                    .map(|record| (record.device_id, record))
                    .collect()
            }
            None => HashMap::new(),
        };

        Ok(Self {
            secret_store,
            devices: RwLock::new(devices),
        })
    }

    pub fn decision(
        &self,
        device_id: Uuid,
        fingerprint: &Fingerprint,
    ) -> Result<TrustDecision, TrustError> {
        let devices = self.devices.read().map_err(|_| TrustError::Unavailable)?;
        Ok(match devices.get(&device_id) {
            None => TrustDecision::Unknown,
            Some(device) if device.fingerprint == fingerprint.to_string() => TrustDecision::Trusted,
            Some(_) => TrustDecision::IdentityChanged,
        })
    }

    pub fn remember(
        &self,
        device_id: Uuid,
        display_name: impl Into<String>,
        fingerprint: &Fingerprint,
        paired_at: impl Into<String>,
    ) -> Result<(), TrustError> {
        let mut devices = self.devices.write().map_err(|_| TrustError::Unavailable)?;
        if let Some(existing) = devices.get(&device_id)
            && existing.fingerprint != fingerprint.to_string()
        {
            return Err(TrustError::IdentityChanged);
        }

        devices.insert(
            device_id,
            TrustedDevice {
                device_id,
                display_name: display_name.into(),
                fingerprint: fingerprint.to_string(),
                paired_at: paired_at.into(),
            },
        );
        persist(self.secret_store, &devices)
    }

    pub fn forget(&self, device_id: Uuid) -> Result<(), TrustError> {
        let mut devices = self.devices.write().map_err(|_| TrustError::Unavailable)?;
        devices.remove(&device_id);
        persist(self.secret_store, &devices)
    }
}

fn persist(
    store: &dyn SecretStore,
    devices: &HashMap<Uuid, TrustedDevice>,
) -> Result<(), TrustError> {
    let records: Vec<&TrustedDevice> = devices.values().collect();
    store.set(TRUST_SLOT, &serde_json::to_vec(&records)?)?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrustedDevice {
    device_id: Uuid,
    display_name: String,
    fingerprint: String,
    paired_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustDecision {
    Unknown,
    Trusted,
    IdentityChanged,
}

#[derive(Debug, Error)]
pub enum TrustError {
    #[error("trusted device storage is unavailable")]
    Unavailable,
    #[error("known device presented a different certificate fingerprint")]
    IdentityChanged,
    #[error("trusted device data is invalid: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error(transparent)]
    Store(#[from] SecretStoreError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::secret_store::MemorySecretStore;

    #[test]
    fn never_overwrites_a_changed_identity() {
        let backend = MemorySecretStore::default();
        let store = TrustStore::load(&backend).expect("trust store");
        let device_id = Uuid::new_v4();
        let original = "00".repeat(32).parse::<Fingerprint>().expect("valid");
        let changed = "11".repeat(32).parse::<Fingerprint>().expect("valid");

        store
            .remember(device_id, "Alice", &original, "2026-08-30T00:00:00Z")
            .expect("remember device");

        assert_eq!(
            store.decision(device_id, &original).expect("decision"),
            TrustDecision::Trusted,
        );
        assert_eq!(
            store.decision(device_id, &changed).expect("decision"),
            TrustDecision::IdentityChanged,
        );
        assert!(matches!(
            store.remember(device_id, "Mallory", &changed, "2026-08-30T00:00:00Z"),
            Err(TrustError::IdentityChanged),
        ));
    }

    #[test]
    fn trust_records_survive_reload() {
        let backend = MemorySecretStore::default();
        let device_id = Uuid::new_v4();
        let fingerprint = "22".repeat(32).parse::<Fingerprint>().expect("valid");
        {
            let store = TrustStore::load(&backend).expect("trust store");
            store
                .remember(device_id, "Bob", &fingerprint, "2026-08-30T00:00:00Z")
                .expect("remember device");
        }

        let reloaded = TrustStore::load(&backend).expect("reloaded trust store");
        assert_eq!(
            reloaded
                .decision(device_id, &fingerprint)
                .expect("decision"),
            TrustDecision::Trusted,
        );
    }
}
