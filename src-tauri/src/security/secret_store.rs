use std::{collections::HashMap, sync::Mutex};

use keyring::{Entry, Error as KeyringError};
use thiserror::Error;

pub trait SecretStore: Send + Sync {
    fn get(&self, slot: &str) -> Result<Option<Vec<u8>>, SecretStoreError>;
    fn set(&self, slot: &str, secret: &[u8]) -> Result<(), SecretStoreError>;
    fn delete(&self, slot: &str) -> Result<(), SecretStoreError>;
}

pub struct SystemSecretStore {
    service: String,
}

impl SystemSecretStore {
    pub fn new(service: impl Into<String>) -> Result<Self, SecretStoreError> {
        if let Err(error) = Entry::store_status() {
            return Err(SecretStoreError::Platform(error.to_string()));
        }
        Ok(Self {
            service: service.into(),
        })
    }

    fn entry(&self, slot: &str) -> Result<Entry, SecretStoreError> {
        Entry::new(&self.service, slot).map_err(SecretStoreError::keyring)
    }
}

impl SecretStore for SystemSecretStore {
    fn get(&self, slot: &str) -> Result<Option<Vec<u8>>, SecretStoreError> {
        match self.entry(slot)?.get_secret() {
            Ok(secret) => Ok(Some(secret)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(error) => Err(SecretStoreError::keyring(error)),
        }
    }

    fn set(&self, slot: &str, secret: &[u8]) -> Result<(), SecretStoreError> {
        self.entry(slot)?
            .set_secret(secret)
            .map_err(SecretStoreError::keyring)
    }

    fn delete(&self, slot: &str) -> Result<(), SecretStoreError> {
        match self.entry(slot)?.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(error) => Err(SecretStoreError::keyring(error)),
        }
    }
}

#[derive(Default)]
pub struct MemorySecretStore {
    values: Mutex<HashMap<String, Vec<u8>>>,
}

impl SecretStore for MemorySecretStore {
    fn get(&self, slot: &str) -> Result<Option<Vec<u8>>, SecretStoreError> {
        let values = self
            .values
            .lock()
            .map_err(|_| SecretStoreError::Unavailable)?;
        Ok(values.get(slot).cloned())
    }

    fn set(&self, slot: &str, secret: &[u8]) -> Result<(), SecretStoreError> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| SecretStoreError::Unavailable)?;
        values.insert(slot.to_owned(), secret.to_vec());
        Ok(())
    }

    fn delete(&self, slot: &str) -> Result<(), SecretStoreError> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| SecretStoreError::Unavailable)?;
        values.remove(slot);
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum SecretStoreError {
    #[error("the operating system credential store is unavailable")]
    Unavailable,
    #[error("the operating system credential store rejected the operation: {0}")]
    Platform(String),
}

impl SecretStoreError {
    fn keyring(error: KeyringError) -> Self {
        Self::Platform(error.to_string())
    }
}
