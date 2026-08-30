use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;
use uuid::{Uuid, Version};

use super::{
    limits::{
        MAX_DISPLAY_NAMES_BYTES, MAX_FILE_NAME_BYTES, MAX_FILES_PER_TRANSFER, MAX_SAFE_INTEGER,
    },
    state::TransferState,
    version::ProtocolVersion,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "../../src/types/generated/")]
pub enum Capability {
    Upload,
    Resume,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct DeviceInfo {
    pub protocol_version: String,
    pub device_id: Uuid,
    pub device_name: String,
    pub platform: String,
    pub fingerprint: String,
    pub capabilities: Vec<Capability>,
}

impl DeviceInfo {
    pub fn validate(&self) -> Result<ProtocolVersion, ValidationError> {
        let version = validate_protocol_version(&self.protocol_version)?;
        validate_uuid_v4(self.device_id)?;
        validate_device_name(&self.device_name)?;
        validate_hex("fingerprint", &self.fingerprint, 64)?;
        if !matches!(self.platform.as_str(), "windows" | "macos" | "linux") {
            return Err(ValidationError::Platform);
        }
        Ok(version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct SenderInfo {
    pub device_id: Uuid,
    pub device_name: String,
    pub fingerprint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct FileManifest {
    pub file_id: Uuid,
    pub display_name: String,
    #[ts(type = "number")]
    pub size: u64,
    pub sha256: String,
    pub modified_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct CreateTransferRequest {
    pub protocol_version: String,
    pub sender: SenderInfo,
    pub session_nonce: String,
    pub files: Vec<FileManifest>,
}

impl CreateTransferRequest {
    pub fn validate(&self) -> Result<ProtocolVersion, ValidationError> {
        let version = validate_protocol_version(&self.protocol_version)?;

        validate_uuid_v4(self.sender.device_id)?;
        validate_device_name(&self.sender.device_name)?;
        validate_hex("sender.fingerprint", &self.sender.fingerprint, 64)?;
        validate_hex("sessionNonce", &self.session_nonce, 64)?;

        if self.files.is_empty() || self.files.len() > MAX_FILES_PER_TRANSFER {
            return Err(ValidationError::FileCount);
        }

        let mut total_name_bytes = 0usize;
        for file in &self.files {
            validate_uuid_v4(file.file_id)?;
            let name_bytes = file.display_name.len();
            if name_bytes == 0 || name_bytes > MAX_FILE_NAME_BYTES {
                return Err(ValidationError::FileName);
            }
            total_name_bytes = total_name_bytes
                .checked_add(name_bytes)
                .ok_or(ValidationError::DisplayNamesTotal)?;
            if file.size > MAX_SAFE_INTEGER {
                return Err(ValidationError::UnsafeInteger);
            }
            validate_hex("files.sha256", &file.sha256, 64)?;
        }

        if total_name_bytes > MAX_DISPLAY_NAMES_BYTES {
            return Err(ValidationError::DisplayNamesTotal);
        }

        Ok(version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct CreateTransferResponse {
    pub transfer_id: Uuid,
    pub state: TransferState,
    pub expires_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct ConfirmedFileOffset {
    pub file_id: Uuid,
    #[ts(type = "number")]
    pub confirmed_offset: u64,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("protocol version is malformed")]
    InvalidProtocolVersion,
    #[error("protocol version is unsupported")]
    UnsupportedProtocolVersion,
    #[error("device name must contain between 1 and 64 UTF-8 bytes")]
    DeviceName,
    #[error("identifier must be an RFC-compatible UUID v4")]
    Uuid,
    #[error("platform must be windows, macos, or linux")]
    Platform,
    #[error("file count must contain between 1 and 100 files")]
    FileCount,
    #[error("file display name has an invalid UTF-8 byte length")]
    FileName,
    #[error("combined file display names exceed the protocol limit")]
    DisplayNamesTotal,
    #[error("numeric value exceeds JavaScript's safe integer range")]
    UnsafeInteger,
    #[error("{0} must be lowercase hexadecimal with the required length")]
    Hex(&'static str),
}

fn validate_device_name(value: &str) -> Result<(), ValidationError> {
    if value.is_empty() || value.len() > 64 {
        return Err(ValidationError::DeviceName);
    }
    Ok(())
}

fn validate_protocol_version(value: &str) -> Result<ProtocolVersion, ValidationError> {
    let version = value
        .parse::<ProtocolVersion>()
        .map_err(|_| ValidationError::InvalidProtocolVersion)?;
    version
        .ensure_compatible()
        .map_err(|_| ValidationError::UnsupportedProtocolVersion)?;
    Ok(version)
}

fn validate_uuid_v4(value: Uuid) -> Result<(), ValidationError> {
    if value.get_version() != Some(Version::Random) {
        return Err(ValidationError::Uuid);
    }
    Ok(())
}

fn validate_hex(field: &'static str, value: &str, length: usize) -> Result<(), ValidationError> {
    if value.len() != length
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(ValidationError::Hex(field));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_request() -> CreateTransferRequest {
        CreateTransferRequest {
            protocol_version: "1.0".to_owned(),
            sender: SenderInfo {
                device_id: Uuid::new_v4(),
                device_name: "Alice-PC".to_owned(),
                fingerprint: "01".repeat(32),
            },
            session_nonce: "02".repeat(32),
            files: vec![FileManifest {
                file_id: Uuid::new_v4(),
                display_name: "文件 example.txt".to_owned(),
                size: 1024,
                sha256: "ab".repeat(32),
                modified_at: "2026-08-30T00:00:00Z".to_owned(),
            }],
        }
    }

    #[test]
    fn accepts_a_valid_manifest() {
        assert_eq!(valid_request().validate(), Ok(ProtocolVersion::CURRENT));
    }

    #[test]
    fn rejects_values_that_cannot_cross_the_js_boundary_exactly() {
        let mut request = valid_request();
        request.files[0].size = MAX_SAFE_INTEGER + 1;

        assert_eq!(request.validate(), Err(ValidationError::UnsafeInteger));
    }

    #[test]
    fn rejects_uppercase_and_malformed_security_values() {
        let mut request = valid_request();
        request.sender.fingerprint = "AB".repeat(32);

        assert_eq!(
            request.validate(),
            Err(ValidationError::Hex("sender.fingerprint")),
        );
    }
}
