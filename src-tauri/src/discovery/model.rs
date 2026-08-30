use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "../../src/types/generated/")]
pub enum DiscoveryMethod {
    Mdns,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct NearbyDevice {
    pub device_id: Uuid,
    pub device_name: String,
    pub platform: Option<String>,
    pub fingerprint: String,
    pub host: String,
    pub port: u16,
    pub addresses: Vec<String>,
    pub discovery_methods: Vec<DiscoveryMethod>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct DiscoverySnapshot {
    pub devices: Vec<NearbyDevice>,
    pub mdns_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct DeviceKey {
    pub(crate) device_id: Uuid,
    pub(crate) fingerprint: String,
}

impl NearbyDevice {
    pub(crate) fn key(&self) -> DeviceKey {
        DeviceKey {
            device_id: self.device_id,
            fingerprint: self.fingerprint.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use ts_rs::{Config, TS};

    use super::*;

    #[test]
    fn typescript_contract_matches_committed_files() {
        let config = Config::default();
        assert_binding::<DiscoveryMethod>(
            &config,
            include_str!("../../../src/types/generated/DiscoveryMethod.ts"),
        );
        assert_binding::<NearbyDevice>(
            &config,
            include_str!("../../../src/types/generated/NearbyDevice.ts"),
        );
        assert_binding::<DiscoverySnapshot>(
            &config,
            include_str!("../../../src/types/generated/DiscoverySnapshot.ts"),
        );
    }

    fn assert_binding<T: TS + 'static>(config: &Config, committed: &str) {
        let generated = T::export_to_string(config).expect("generate TypeScript binding");
        assert_eq!(
            normalize(committed),
            normalize(&generated),
            "{} binding is stale",
            T::name(config),
        );
    }

    fn normalize(value: &str) -> String {
        value
            .chars()
            .filter(|character| {
                !character.is_whitespace() && *character != ',' && *character != ';'
            })
            .collect::<String>()
            .replace("=|", "=")
    }
}
