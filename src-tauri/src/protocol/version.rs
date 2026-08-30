use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

pub const PROTOCOL_VERSION: &str = "1.0";
pub const SUPPORTED_PROTOCOL_MAJOR: u16 = 1;
pub const SUPPORTED_PROTOCOL_MINOR: u16 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "../../src/types/generated/")]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
}

impl ProtocolVersion {
    pub const CURRENT: Self = Self {
        major: SUPPORTED_PROTOCOL_MAJOR,
        minor: SUPPORTED_PROTOCOL_MINOR,
    };

    pub fn ensure_compatible(self) -> Result<(), VersionError> {
        if self.major != SUPPORTED_PROTOCOL_MAJOR {
            return Err(VersionError::UnsupportedMajor(self.major));
        }

        Ok(())
    }
}

impl fmt::Display for ProtocolVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.major, self.minor)
    }
}

impl FromStr for ProtocolVersion {
    type Err = VersionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (major, minor) = value.split_once('.').ok_or(VersionError::InvalidFormat)?;
        if major.is_empty() || minor.is_empty() || minor.contains('.') {
            return Err(VersionError::InvalidFormat);
        }

        Ok(Self {
            major: major.parse().map_err(|_| VersionError::InvalidFormat)?,
            minor: minor.parse().map_err(|_| VersionError::InvalidFormat)?,
        })
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VersionError {
    #[error("protocol version must use major.minor decimal format")]
    InvalidFormat,
    #[error("protocol major version {0} is not supported")]
    UnsupportedMajor(u16),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_protocol_versions() {
        let version = "1.7".parse::<ProtocolVersion>().expect("valid version");

        assert_eq!(version, ProtocolVersion { major: 1, minor: 7 });
        assert_eq!(version.to_string(), "1.7");
        assert!(version.ensure_compatible().is_ok());
    }

    #[test]
    fn rejects_malformed_and_unsupported_versions() {
        assert_eq!(
            "1".parse::<ProtocolVersion>(),
            Err(VersionError::InvalidFormat)
        );
        assert_eq!(
            "1.2.3".parse::<ProtocolVersion>(),
            Err(VersionError::InvalidFormat)
        );
        assert_eq!(
            "2.0"
                .parse::<ProtocolVersion>()
                .expect("valid shape")
                .ensure_compatible(),
            Err(VersionError::UnsupportedMajor(2)),
        );
    }
}
