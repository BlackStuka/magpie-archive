use std::collections::{BTreeMap, BTreeSet, HashMap};

use uuid::Uuid;

use super::model::{DeviceKey, DiscoveryMethod, NearbyDevice};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Observation {
    pub(crate) service_id: String,
    pub(crate) device_id: Uuid,
    pub(crate) device_name: String,
    pub(crate) platform: Option<String>,
    pub(crate) fingerprint: String,
    pub(crate) host: String,
    pub(crate) port: u16,
    pub(crate) addresses: BTreeSet<String>,
    pub(crate) method: DiscoveryMethod,
}

impl Observation {
    fn key(&self) -> DeviceKey {
        DeviceKey {
            device_id: self.device_id,
            fingerprint: self.fingerprint.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DiscoveryUpdate {
    Online(NearbyDevice),
    Changed(NearbyDevice),
    Offline(NearbyDevice),
}

#[derive(Default)]
pub(crate) struct DeviceRegistry {
    devices: HashMap<DeviceKey, DeviceRecord>,
    services: HashMap<String, DeviceKey>,
}

impl DeviceRegistry {
    pub(crate) fn upsert(&mut self, observation: Observation) -> Vec<DiscoveryUpdate> {
        let mut updates = Vec::new();
        let key = observation.key();

        if let Some(previous_key) = self.services.get(&observation.service_id).cloned()
            && previous_key != key
        {
            updates.extend(self.remove(&observation.service_id));
        }

        let before = self.devices.get(&key).and_then(DeviceRecord::aggregate);
        let service_id = observation.service_id.clone();
        let record = self.devices.entry(key.clone()).or_default();
        record.preferred_service = service_id.clone();
        record.observations.insert(service_id.clone(), observation);
        self.services.insert(service_id, key);
        let Some(after) = record.aggregate() else {
            return updates;
        };

        match before {
            None => updates.push(DiscoveryUpdate::Online(after)),
            Some(previous) if previous != after => {
                updates.push(DiscoveryUpdate::Changed(after));
            }
            Some(_) => {}
        }

        updates
    }

    pub(crate) fn remove(&mut self, service_id: &str) -> Vec<DiscoveryUpdate> {
        let Some(key) = self.services.remove(service_id) else {
            return Vec::new();
        };
        let Some(record) = self.devices.get_mut(&key) else {
            return Vec::new();
        };

        let Some(before) = record.aggregate() else {
            self.devices.remove(&key);
            return Vec::new();
        };
        record.observations.remove(service_id);
        if record.observations.is_empty() {
            self.devices.remove(&key);
            return vec![DiscoveryUpdate::Offline(before)];
        }

        if record.preferred_service == service_id {
            record.preferred_service = record
                .observations
                .keys()
                .next()
                .cloned()
                .unwrap_or_default();
        }
        let Some(after) = record.aggregate() else {
            return Vec::new();
        };
        if before == after {
            Vec::new()
        } else {
            vec![DiscoveryUpdate::Changed(after)]
        }
    }

    pub(crate) fn devices(&self) -> Vec<NearbyDevice> {
        let mut devices: Vec<_> = self
            .devices
            .values()
            .filter_map(DeviceRecord::aggregate)
            .collect();
        devices.sort_by(|left, right| {
            left.device_name
                .to_lowercase()
                .cmp(&right.device_name.to_lowercase())
                .then_with(|| left.device_id.cmp(&right.device_id))
                .then_with(|| left.fingerprint.cmp(&right.fingerprint))
        });
        devices
    }

    pub(crate) fn mdns_service_ids(&self) -> Vec<String> {
        self.devices
            .values()
            .flat_map(|record| record.observations.values())
            .filter(|observation| observation.method == DiscoveryMethod::Mdns)
            .map(|observation| observation.service_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

#[derive(Default)]
struct DeviceRecord {
    observations: BTreeMap<String, Observation>,
    preferred_service: String,
}

impl DeviceRecord {
    fn aggregate(&self) -> Option<NearbyDevice> {
        let primary = self
            .observations
            .get(&self.preferred_service)
            .or_else(|| self.observations.values().next())?;
        let mut addresses = BTreeSet::new();
        let mut methods = BTreeSet::new();
        for observation in self.observations.values() {
            addresses.extend(observation.addresses.iter().cloned());
            methods.insert(observation.method);
        }

        Some(NearbyDevice {
            device_id: primary.device_id,
            device_name: primary.device_name.clone(),
            platform: primary.platform.clone(),
            fingerprint: primary.fingerprint.clone(),
            host: primary.host.clone(),
            port: primary.port,
            addresses: addresses.into_iter().collect(),
            discovery_methods: methods.into_iter().collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation(
        service_id: &str,
        device_id: Uuid,
        name: &str,
        fingerprint_byte: &str,
        address: &str,
    ) -> Observation {
        Observation {
            service_id: service_id.to_owned(),
            device_id,
            device_name: name.to_owned(),
            platform: Some("windows".to_owned()),
            fingerprint: fingerprint_byte.repeat(32),
            host: format!("{device_id}.local"),
            port: 53_318,
            addresses: BTreeSet::from([address.to_owned()]),
            method: DiscoveryMethod::Mdns,
        }
    }

    #[test]
    fn merges_multiple_interfaces_without_duplicate_devices() {
        let mut registry = DeviceRegistry::default();
        let device_id = Uuid::new_v4();

        registry.upsert(observation(
            "service-a",
            device_id,
            "Alice",
            "11",
            "10.0.0.2",
        ));
        registry.upsert(observation(
            "service-b",
            device_id,
            "Alice",
            "11",
            "192.168.1.2",
        ));

        let devices = registry.devices();
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].addresses, ["10.0.0.2", "192.168.1.2"]);
    }

    #[test]
    fn keeps_same_name_devices_separate() {
        let mut registry = DeviceRegistry::default();
        registry.upsert(observation(
            "service-a",
            Uuid::new_v4(),
            "Office-PC",
            "22",
            "10.0.0.2",
        ));
        registry.upsert(observation(
            "service-b",
            Uuid::new_v4(),
            "Office-PC",
            "33",
            "10.0.0.3",
        ));

        assert_eq!(registry.devices().len(), 2);
    }

    #[test]
    fn removes_a_device_only_after_its_last_service_disappears() {
        let mut registry = DeviceRegistry::default();
        let device_id = Uuid::new_v4();
        registry.upsert(observation(
            "service-a",
            device_id,
            "Alice",
            "44",
            "10.0.0.2",
        ));
        registry.upsert(observation(
            "service-b",
            device_id,
            "Alice",
            "44",
            "10.0.0.3",
        ));

        assert!(matches!(
            registry.remove("service-a").as_slice(),
            [DiscoveryUpdate::Changed(_)]
        ));
        assert!(matches!(
            registry.remove("service-b").as_slice(),
            [DiscoveryUpdate::Offline(_)]
        ));
        assert!(registry.devices().is_empty());
    }

    #[test]
    fn changed_fingerprint_never_overwrites_the_old_identity() {
        let mut registry = DeviceRegistry::default();
        let device_id = Uuid::new_v4();
        registry.upsert(observation("old", device_id, "Alice", "55", "10.0.0.2"));
        registry.upsert(observation("new", device_id, "Alice", "66", "10.0.0.2"));

        assert_eq!(registry.devices().len(), 2);
    }

    #[test]
    fn exposes_only_mdns_services_for_active_verification() {
        let mut registry = DeviceRegistry::default();
        let device_id = Uuid::new_v4();
        registry.upsert(observation(
            "service-a",
            device_id,
            "Alice",
            "77",
            "10.0.0.2",
        ));
        let mut manual = observation("manual:alice", device_id, "Alice", "77", "10.0.0.2");
        manual.method = DiscoveryMethod::Manual;
        registry.upsert(manual);

        assert_eq!(registry.mdns_service_ids(), ["service-a"]);
    }
}
