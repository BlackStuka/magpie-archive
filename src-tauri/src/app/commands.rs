use serde::Serialize;
use tauri::State;

use crate::protocol::PROTOCOL_VERSION;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_version_matches_the_network_contract() {
        assert_eq!(PROTOCOL_VERSION, "1.0");
    }
}
