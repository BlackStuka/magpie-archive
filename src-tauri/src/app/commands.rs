use serde::Serialize;

const PROTOCOL_VERSION: &str = "1.0";

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AppInfo {
    name: &'static str,
    version: &'static str,
    protocol_version: &'static str,
    platform: &'static str,
    runtime: &'static str,
}

#[tauri::command]
pub(crate) fn get_app_info() -> AppInfo {
    AppInfo {
        name: "Magpie",
        version: env!("CARGO_PKG_VERSION"),
        protocol_version: PROTOCOL_VERSION,
        platform: std::env::consts::OS,
        runtime: "tauri",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_exposes_the_protocol_contract() {
        let info = get_app_info();

        assert_eq!(info.name, "Magpie");
        assert_eq!(info.protocol_version, "1.0");
        assert_eq!(info.runtime, "tauri");
    }
}
