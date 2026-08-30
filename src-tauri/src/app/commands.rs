use serde::Serialize;
use tauri::State;

use crate::{
    discovery::{DiscoveryError, DiscoverySnapshot, NearbyDevice},
    protocol::PROTOCOL_VERSION,
};

use super::runtime::SecurityRuntime;

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AppInfo {
    name: &'static str,
    version: &'static str,
    protocol_version: &'static str,
    platform: &'static str,
    runtime: &'static str,
    device_id: String,
    fingerprint: String,
    service_port: u16,
}

#[tauri::command]
pub(crate) fn get_app_info(security: State<'_, SecurityRuntime>) -> AppInfo {
    AppInfo {
        name: "Magpie",
        version: env!("CARGO_PKG_VERSION"),
        protocol_version: PROTOCOL_VERSION,
        platform: std::env::consts::OS,
        runtime: "tauri",
        device_id: security.identity().device_id().to_string(),
        fingerprint: security.identity().fingerprint().to_string(),
        service_port: security.service_port(),
    }
}

#[tauri::command]
pub(crate) fn get_nearby_devices(
    security: State<'_, SecurityRuntime>,
) -> Result<DiscoverySnapshot, IpcError> {
    security.discovery().snapshot().map_err(IpcError::from)
}

#[tauri::command]
pub(crate) async fn connect_manual(
    address: String,
    security: State<'_, SecurityRuntime>,
) -> Result<NearbyDevice, IpcError> {
    security
        .discovery()
        .connect_manual(&address)
        .await
        .map_err(IpcError::from)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IpcError {
    code: &'static str,
    message: &'static str,
    retryable: bool,
}

impl From<DiscoveryError> for IpcError {
    fn from(error: DiscoveryError) -> Self {
        match error {
            DiscoveryError::RegistryUnavailable => Self {
                code: "discovery_unavailable",
                message: "Device discovery is temporarily unavailable.",
                retryable: true,
            },
            DiscoveryError::SelfConnection => Self {
                code: "self_connection",
                message: "The address points to this Magpie instance.",
                retryable: false,
            },
            DiscoveryError::Manual(_) => Self {
                code: "manual_connection_failed",
                message: "The secure connection to the supplied address failed.",
                retryable: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_version_matches_the_network_contract() {
        assert_eq!(PROTOCOL_VERSION, "1.0");
    }
}
