use std::{collections::BTreeSet, net::SocketAddr, time::Duration};

use thiserror::Error;
use tokio::{net::lookup_host, time::timeout};

use crate::{
    protocol::DeviceInfo,
    security::{DeviceIdentity, tls::fetch_device_info},
};

const DEFAULT_PORT: u16 = 53_318;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_RESOLVED_ADDRESSES: usize = 8;

pub(crate) struct ManualConnection {
    pub(crate) info: DeviceInfo,
    pub(crate) input_host: String,
    pub(crate) remote_address: SocketAddr,
}

pub(crate) async fn connect(
    input: &str,
    identity: &DeviceIdentity,
) -> Result<ManualConnection, ManualConnectError> {
    let target = ManualTarget::parse(input)?;
    timeout(CONNECT_TIMEOUT, async {
        let addresses: BTreeSet<_> = lookup_host((target.host.as_str(), target.port))
            .await
            .map_err(|_| ManualConnectError::Resolve)?
            .take(MAX_RESOLVED_ADDRESSES)
            .collect();
        if addresses.is_empty() {
            return Err(ManualConnectError::Resolve);
        }

        for address in addresses {
            if let Ok(info) = fetch_device_info(address, identity, None).await {
                return Ok(ManualConnection {
                    info,
                    input_host: target.host.clone(),
                    remote_address: address,
                });
            }
        }

        Err(ManualConnectError::Connection)
    })
    .await
    .map_err(|_| ManualConnectError::Timeout)?
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ManualTarget {
    host: String,
    port: u16,
}

impl ManualTarget {
    fn parse(input: &str) -> Result<Self, ManualConnectError> {
        let value = input.trim();
        if value.is_empty()
            || value.len() > 255
            || value.chars().any(char::is_whitespace)
            || value.contains("://")
            || value.contains(['/', '?', '#'])
        {
            return Err(ManualConnectError::InvalidAddress);
        }

        if let Ok(address) = value.parse::<SocketAddr>() {
            return Self::new(address.ip().to_string(), address.port());
        }
        if value.parse::<std::net::IpAddr>().is_ok() {
            return Self::new(value.to_owned(), DEFAULT_PORT);
        }

        if let Some(bracketed) = value.strip_prefix('[') {
            let (host, suffix) = bracketed
                .split_once(']')
                .ok_or(ManualConnectError::InvalidAddress)?;
            let port = if suffix.is_empty() {
                DEFAULT_PORT
            } else {
                suffix
                    .strip_prefix(':')
                    .ok_or(ManualConnectError::InvalidAddress)?
                    .parse()
                    .map_err(|_| ManualConnectError::InvalidAddress)?
            };
            if host.parse::<std::net::Ipv6Addr>().is_err() {
                return Err(ManualConnectError::InvalidAddress);
            }
            return Self::new(host.to_owned(), port);
        }

        let colon_count = value.bytes().filter(|byte| *byte == b':').count();
        let (host, port) = match colon_count {
            0 => (value, DEFAULT_PORT),
            1 => {
                let (host, port) = value
                    .rsplit_once(':')
                    .ok_or(ManualConnectError::InvalidAddress)?;
                let port = port
                    .parse()
                    .map_err(|_| ManualConnectError::InvalidAddress)?;
                (host, port)
            }
            _ => return Err(ManualConnectError::InvalidAddress),
        };
        if !is_valid_hostname(host) {
            return Err(ManualConnectError::InvalidAddress);
        }
        Self::new(host.to_ascii_lowercase(), port)
    }

    fn new(host: String, port: u16) -> Result<Self, ManualConnectError> {
        if host.is_empty() || port == 0 {
            return Err(ManualConnectError::InvalidAddress);
        }
        Ok(Self { host, port })
    }
}

fn is_valid_hostname(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum ManualConnectError {
    #[error("manual address must be host[:port], IPv4[:port], or [IPv6]:port")]
    InvalidAddress,
    #[error("manual address could not be resolved")]
    Resolve,
    #[error("no resolved address accepted the secure connection")]
    Connection,
    #[error("manual connection timed out")]
    Timeout,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_manual_address_forms() {
        assert_eq!(
            ManualTarget::parse("192.168.1.5").expect("IPv4"),
            ManualTarget {
                host: "192.168.1.5".to_owned(),
                port: DEFAULT_PORT,
            }
        );
        assert_eq!(
            ManualTarget::parse("Alice-PC.local:54400").expect("hostname"),
            ManualTarget {
                host: "alice-pc.local".to_owned(),
                port: 54_400,
            }
        );
        assert_eq!(
            ManualTarget::parse("[::1]:53318").expect("IPv6"),
            ManualTarget {
                host: "::1".to_owned(),
                port: DEFAULT_PORT,
            }
        );
    }

    #[test]
    fn rejects_urls_paths_and_ambiguous_addresses() {
        for value in [
            "https://192.168.1.5",
            "host.local/path",
            "host.local:0",
            "host name.local",
            "2001:db8::invalid",
        ] {
            assert_eq!(
                ManualTarget::parse(value),
                Err(ManualConnectError::InvalidAddress),
                "accepted {value}"
            );
        }
    }
}
