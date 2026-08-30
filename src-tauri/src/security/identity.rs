use base64::{Engine as _, engine::general_purpose::STANDARD};
use rcgen::{
    CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair,
    KeyUsagePurpose, PKCS_ECDSA_P256_SHA256,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;
use x509_parser::parse_x509_certificate;

use super::{
    Fingerprint,
    secret_store::{SecretStore, SecretStoreError},
};

const IDENTITY_SLOT: &str = "device-identity-v1";

#[derive(Clone)]
pub struct DeviceIdentity {
    device_id: Uuid,
    device_name: String,
    certificate_der: Vec<u8>,
    private_key_der: Vec<u8>,
    fingerprint: Fingerprint,
}

impl DeviceIdentity {
    pub fn load_or_create(
        store: &dyn SecretStore,
        device_name: &str,
    ) -> Result<Self, IdentityError> {
        validate_device_name(device_name)?;

        if let Some(encoded) = store.get(IDENTITY_SLOT)? {
            return Self::decode(&encoded);
        }

        let identity = Self::generate(device_name)?;
        store.set(IDENTITY_SLOT, &identity.encode()?)?;
        Ok(identity)
    }

    pub fn generate(device_name: &str) -> Result<Self, IdentityError> {
        validate_device_name(device_name)?;

        let signing_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
        let mut params = CertificateParams::new(vec!["magpie.local".to_owned()])?;
        let mut distinguished_name = DistinguishedName::new();
        distinguished_name.push(DnType::CommonName, device_name);
        params.distinguished_name = distinguished_name;
        params.is_ca = IsCa::NoCa;
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![
            ExtendedKeyUsagePurpose::ServerAuth,
            ExtendedKeyUsagePurpose::ClientAuth,
        ];

        let certificate = params.self_signed(&signing_key)?;
        let certificate_der = certificate.der().to_vec();
        let private_key_der = signing_key.serialize_der();
        let fingerprint = Fingerprint::from_certificate_der(&certificate_der);

        Ok(Self {
            device_id: Uuid::new_v4(),
            device_name: device_name.to_owned(),
            certificate_der,
            private_key_der,
            fingerprint,
        })
    }

    pub const fn device_id(&self) -> Uuid {
        self.device_id
    }

    pub fn device_name(&self) -> &str {
        &self.device_name
    }

    pub fn certificate_der(&self) -> &[u8] {
        &self.certificate_der
    }

    pub fn private_key_der(&self) -> &[u8] {
        &self.private_key_der
    }

    pub fn fingerprint(&self) -> &Fingerprint {
        &self.fingerprint
    }

    fn encode(&self) -> Result<Vec<u8>, IdentityError> {
        serde_json::to_vec(&StoredIdentity {
            device_id: self.device_id,
            device_name: self.device_name.clone(),
            certificate_der: STANDARD.encode(&self.certificate_der),
            private_key_der: STANDARD.encode(&self.private_key_der),
        })
        .map_err(IdentityError::Serialize)
    }

    fn decode(encoded: &[u8]) -> Result<Self, IdentityError> {
        let stored: StoredIdentity =
            serde_json::from_slice(encoded).map_err(IdentityError::Serialize)?;
        validate_device_name(&stored.device_name)?;
        let certificate_der = STANDARD
            .decode(stored.certificate_der)
            .map_err(IdentityError::Base64)?;
        let private_key_der = STANDARD
            .decode(stored.private_key_der)
            .map_err(IdentityError::Base64)?;
        validate_certificate(&certificate_der)?;
        if private_key_der.is_empty() {
            return Err(IdentityError::InvalidPrivateKey);
        }

        let fingerprint = Fingerprint::from_certificate_der(&certificate_der);
        Ok(Self {
            device_id: stored.device_id,
            device_name: stored.device_name,
            certificate_der,
            private_key_der,
            fingerprint,
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredIdentity {
    device_id: Uuid,
    device_name: String,
    certificate_der: String,
    private_key_der: String,
}

fn validate_device_name(device_name: &str) -> Result<(), IdentityError> {
    if device_name.is_empty() || device_name.len() > 64 {
        return Err(IdentityError::InvalidDeviceName);
    }
    Ok(())
}

fn validate_certificate(certificate_der: &[u8]) -> Result<(), IdentityError> {
    let (remaining, certificate) =
        parse_x509_certificate(certificate_der).map_err(|_| IdentityError::InvalidCertificate)?;
    if !remaining.is_empty()
        || certificate.subject() != certificate.issuer()
        || !certificate.validity().is_valid()
        || certificate.verify_signature(None).is_err()
    {
        return Err(IdentityError::InvalidCertificate);
    }
    Ok(())
}

#[derive(Debug, Error)]
pub enum IdentityError {
    #[error("device name must contain between 1 and 64 UTF-8 bytes")]
    InvalidDeviceName,
    #[error("stored device certificate is invalid")]
    InvalidCertificate,
    #[error("stored device private key is invalid")]
    InvalidPrivateKey,
    #[error("failed to generate device certificate: {0}")]
    Generate(#[from] rcgen::Error),
    #[error("failed to encode or decode device identity: {0}")]
    Serialize(serde_json::Error),
    #[error("stored device identity contains invalid base64: {0}")]
    Base64(base64::DecodeError),
    #[error(transparent)]
    Store(#[from] SecretStoreError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::secret_store::MemorySecretStore;

    #[test]
    fn persists_a_stable_identity_without_plaintext_files() {
        let store = MemorySecretStore::default();
        let first = DeviceIdentity::load_or_create(&store, "Alice-PC").expect("first identity");
        let second =
            DeviceIdentity::load_or_create(&store, "ignored-new-name").expect("stored identity");

        assert_eq!(first.device_id(), second.device_id());
        assert_eq!(first.fingerprint(), second.fingerprint());
        assert_eq!(second.device_name(), "Alice-PC");
        assert_eq!(first.certificate_der(), second.certificate_der());
    }
}
