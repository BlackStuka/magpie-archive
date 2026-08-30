use std::{collections::BTreeSet, sync::Arc};

use mdns_sd::{DaemonStatus, ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};
use tauri::{AppHandle, Emitter};
use thiserror::Error;
use tokio::{runtime::Handle as TokioHandle, task::JoinHandle};
use uuid::{Uuid, Version};

use crate::{
    protocol::version::SUPPORTED_PROTOCOL_MAJOR,
    security::{DeviceIdentity, Fingerprint},
};

use super::{
    manual::{self, ManualConnectError},
    model::{DeviceKey, DiscoveryMethod, DiscoverySnapshot, NearbyDevice},
    registry::{DeviceRegistry, DiscoveryUpdate, Observation},
};

pub(crate) const SERVICE_TYPE: &str = "_magpie._tcp.local.";
pub(crate) const DEVICE_ONLINE_EVENT: &str = "magpie://device/online";
pub(crate) const DEVICE_OFFLINE_EVENT: &str = "magpie://device/offline";
pub(crate) const DEVICE_CHANGED_EVENT: &str = "magpie://device/changed";
const VERIFY_INTERVAL: std::time::Duration = std::time::Duration::from_secs(2);
const VERIFY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(7);
const SHUTDOWN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(1);

pub(crate) struct DiscoveryService {
    app: AppHandle,
    identity: Arc<DeviceIdentity>,
    registry: Arc<std::sync::RwLock<DeviceRegistry>>,
    mdns: Option<MdnsRuntime>,
}

impl DiscoveryService {
    pub(crate) fn start(
        app: AppHandle,
        identity: Arc<DeviceIdentity>,
        port: u16,
        runtime: &TokioHandle,
    ) -> Self {
        let registry = Arc::new(std::sync::RwLock::new(DeviceRegistry::default()));
        let mdns = match MdnsRuntime::start(
            app.clone(),
            Arc::clone(&identity),
            port,
            Arc::clone(&registry),
            runtime,
        ) {
            Ok(runtime) => Some(runtime),
            Err(error) => {
                tracing::warn!(error = %error, "mDNS is unavailable; manual connections remain enabled");
                None
            }
        };

        Self {
            app,
            identity,
            registry,
            mdns,
        }
    }

    pub(crate) fn snapshot(&self) -> Result<DiscoverySnapshot, DiscoveryError> {
        let registry = self
            .registry
            .read()
            .map_err(|_| DiscoveryError::RegistryUnavailable)?;
        Ok(DiscoverySnapshot {
            devices: registry.devices(),
            mdns_available: self.mdns.is_some(),
        })
    }

    pub(crate) async fn connect_manual(
        &self,
        address: &str,
    ) -> Result<NearbyDevice, DiscoveryError> {
        let connection = manual::connect(address, &self.identity).await?;
        if connection.info.device_id == self.identity.device_id()
            && connection.info.fingerprint == self.identity.fingerprint().to_string()
        {
            return Err(DiscoveryError::SelfConnection);
        }

        let key = DeviceKey {
            device_id: connection.info.device_id,
            fingerprint: connection.info.fingerprint.clone(),
        };
        let observation = Observation {
            service_id: format!(
                "manual:{}:{}",
                connection.info.device_id, connection.info.fingerprint
            ),
            device_id: connection.info.device_id,
            device_name: connection.info.device_name,
            platform: Some(connection.info.platform),
            fingerprint: connection.info.fingerprint,
            host: connection.input_host,
            port: connection.remote_address.port(),
            addresses: BTreeSet::from([connection.remote_address.ip().to_string()]),
            method: DiscoveryMethod::Manual,
        };
        apply_observation(&self.registry, &self.app, observation)?;

        self.registry
            .read()
            .map_err(|_| DiscoveryError::RegistryUnavailable)?
            .devices()
            .into_iter()
            .find(|device| device.key() == key)
            .ok_or(DiscoveryError::RegistryUnavailable)
    }
}

struct MdnsRuntime {
    daemon: ServiceDaemon,
    browser_task: JoinHandle<()>,
    verifier_task: JoinHandle<()>,
}

impl MdnsRuntime {
    fn start(
        app: AppHandle,
        identity: Arc<DeviceIdentity>,
        port: u16,
        registry: Arc<std::sync::RwLock<DeviceRegistry>>,
        runtime: &TokioHandle,
    ) -> Result<Self, MdnsError> {
        let daemon = ServiceDaemon::new()?;
        let properties = std::collections::HashMap::from([
            ("v".to_owned(), SUPPORTED_PROTOCOL_MAJOR.to_string()),
            ("id".to_owned(), identity.device_id().to_string()),
            ("name".to_owned(), identity.device_name().to_owned()),
            ("fp".to_owned(), identity.fingerprint().to_string()),
            ("platform".to_owned(), std::env::consts::OS.to_owned()),
        ]);
        let instance_name = identity.device_id().to_string();
        let hostname = format!("{instance_name}.local.");
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            &instance_name,
            &hostname,
            "",
            port,
            properties,
        )?
        .enable_addr_auto();
        daemon.register(info)?;
        let receiver = daemon.browse(SERVICE_TYPE)?;
        let local_device_id = identity.device_id();
        let local_fingerprint = identity.fingerprint().to_string();
        let browser_app = app.clone();
        let browser_registry = Arc::clone(&registry);
        let browser_task = runtime.spawn(async move {
            while let Ok(event) = receiver.recv_async().await {
                match event {
                    ServiceEvent::ServiceResolved(info) => {
                        tracing::debug!(service = %info.get_fullname(), "mDNS service resolved");
                        let Ok(observation) = observation_from_resolved(&info) else {
                            continue;
                        };
                        if observation.device_id == local_device_id
                            && observation.fingerprint == local_fingerprint
                        {
                            continue;
                        }
                        if let Err(error) =
                            apply_observation(&browser_registry, &browser_app, observation)
                        {
                            tracing::error!(error = %error, "failed to update discovered devices");
                        }
                    }
                    ServiceEvent::ServiceRemoved(_, fullname) => {
                        tracing::debug!(service = %fullname, "mDNS service removed");
                        if let Err(error) = remove_service(
                            &browser_registry,
                            &browser_app,
                            &fullname.to_ascii_lowercase(),
                        ) {
                            tracing::error!(error = %error, "failed to remove a discovered device");
                        }
                    }
                    _ => {}
                }
            }
        });

        let verifier_daemon = daemon.clone();
        let verifier_registry = Arc::clone(&registry);
        let verifier_task = runtime.spawn(async move {
            let mut interval = tokio::time::interval(VERIFY_INTERVAL);
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            interval.tick().await;

            loop {
                interval.tick().await;
                let service_ids = match verifier_registry.read() {
                    Ok(registry) => registry.mdns_service_ids(),
                    Err(_) => {
                        tracing::error!("failed to read discovered devices for verification");
                        continue;
                    }
                };

                for service_id in service_ids {
                    if let Err(error) = verifier_daemon.verify(service_id.clone(), VERIFY_TIMEOUT) {
                        tracing::warn!(service = %service_id, error = %error, "failed to verify mDNS service");
                    }
                }
            }
        });

        Ok(Self {
            daemon,
            browser_task,
            verifier_task,
        })
    }
}

impl Drop for MdnsRuntime {
    fn drop(&mut self) {
        self.verifier_task.abort();
        self.browser_task.abort();
        let _ = self.daemon.stop_browse(SERVICE_TYPE);
        match self.daemon.shutdown() {
            Ok(receiver) => {
                if !matches!(
                    receiver.recv_timeout(SHUTDOWN_TIMEOUT),
                    Ok(DaemonStatus::Shutdown)
                ) {
                    tracing::warn!("mDNS daemon did not finish graceful shutdown in time");
                }
            }
            Err(error) => {
                tracing::warn!(error = %error, "failed to request mDNS daemon shutdown");
            }
        }
    }
}

fn observation_from_resolved(info: &ResolvedService) -> Result<Observation, MdnsError> {
    if !info.is_valid() || info.get_port() == 0 {
        return Err(MdnsError::InvalidRecord);
    }
    let version = required_property(info, "v")?;
    if version != SUPPORTED_PROTOCOL_MAJOR.to_string() {
        return Err(MdnsError::UnsupportedVersion);
    }
    let device_id = required_property(info, "id")?
        .parse::<Uuid>()
        .map_err(|_| MdnsError::InvalidRecord)?;
    if device_id.get_version() != Some(Version::Random) {
        return Err(MdnsError::InvalidRecord);
    }
    let device_name = required_property(info, "name")?;
    if device_name.is_empty() || device_name.len() > 64 {
        return Err(MdnsError::InvalidRecord);
    }
    let fingerprint = required_property(info, "fp")?
        .parse::<Fingerprint>()
        .map_err(|_| MdnsError::InvalidRecord)?
        .to_string();
    let platform = info
        .get_property_val_str("platform")
        .map(str::to_owned)
        .filter(|value| matches!(value.as_str(), "windows" | "macos" | "linux"));
    let addresses: BTreeSet<_> = info
        .get_addresses()
        .iter()
        .map(ToString::to_string)
        .collect();
    if addresses.is_empty() {
        return Err(MdnsError::InvalidRecord);
    }
    let host = info.get_hostname().trim_end_matches('.').to_owned();
    if host.is_empty() {
        return Err(MdnsError::InvalidRecord);
    }

    Ok(Observation {
        service_id: info.get_fullname().to_ascii_lowercase(),
        device_id,
        device_name: device_name.to_owned(),
        platform,
        fingerprint,
        host,
        port: info.get_port(),
        addresses,
        method: DiscoveryMethod::Mdns,
    })
}

fn required_property<'a>(info: &'a ResolvedService, key: &str) -> Result<&'a str, MdnsError> {
    info.get_property_val_str(key)
        .filter(|value| !value.is_empty())
        .ok_or(MdnsError::InvalidRecord)
}

fn apply_observation(
    registry: &std::sync::RwLock<DeviceRegistry>,
    app: &AppHandle,
    observation: Observation,
) -> Result<(), DiscoveryError> {
    let updates = registry
        .write()
        .map_err(|_| DiscoveryError::RegistryUnavailable)?
        .upsert(observation);
    emit_updates(app, updates);
    Ok(())
}

fn remove_service(
    registry: &std::sync::RwLock<DeviceRegistry>,
    app: &AppHandle,
    service_id: &str,
) -> Result<(), DiscoveryError> {
    let updates = registry
        .write()
        .map_err(|_| DiscoveryError::RegistryUnavailable)?
        .remove(service_id);
    emit_updates(app, updates);
    Ok(())
}

fn emit_updates(app: &AppHandle, updates: Vec<DiscoveryUpdate>) {
    for update in updates {
        let (event, device) = match &update {
            DiscoveryUpdate::Online(device) => ("online", device),
            DiscoveryUpdate::Changed(device) => ("changed", device),
            DiscoveryUpdate::Offline(device) => ("offline", device),
        };
        tracing::info!(event, device_id = %device.device_id, "device discovery state changed");
        let result = match update {
            DiscoveryUpdate::Online(device) => app.emit(DEVICE_ONLINE_EVENT, device),
            DiscoveryUpdate::Changed(device) => app.emit(DEVICE_CHANGED_EVENT, device),
            DiscoveryUpdate::Offline(device) => app.emit(DEVICE_OFFLINE_EVENT, device),
        };
        if let Err(error) = result {
            tracing::warn!(error = %error, "failed to emit a device discovery event");
        }
    }
}

#[derive(Debug, Error)]
pub(crate) enum DiscoveryError {
    #[error("the discovered device registry is unavailable")]
    RegistryUnavailable,
    #[error("the address points back to this Magpie instance")]
    SelfConnection,
    #[error(transparent)]
    Manual(#[from] ManualConnectError),
}

#[derive(Debug, Error)]
enum MdnsError {
    #[error("mDNS operation failed: {0}")]
    Daemon(#[from] mdns_sd::Error),
    #[error("mDNS record is invalid")]
    InvalidRecord,
    #[error("mDNS record uses an unsupported protocol version")]
    UnsupportedVersion,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_verification_meets_the_offline_deadline() {
        assert!(
            VERIFY_INTERVAL + VERIFY_TIMEOUT <= std::time::Duration::from_secs(10),
            "mDNS verification must remove an unreachable device within ten seconds",
        );
    }

    #[test]
    fn parses_a_protocol_compliant_service_record() {
        let device_id = Uuid::new_v4();
        let properties = std::collections::HashMap::from([
            ("v".to_owned(), "1".to_owned()),
            ("id".to_owned(), device_id.to_string()),
            ("name".to_owned(), "Alice-PC".to_owned()),
            ("fp".to_owned(), "ab".repeat(32)),
            ("platform".to_owned(), "windows".to_owned()),
        ]);
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            &device_id.to_string(),
            "alice.local.",
            "192.168.1.5,10.0.0.5",
            53_318,
            properties,
        )
        .expect("service info")
        .as_resolved_service();

        let observation = observation_from_resolved(&info).expect("valid observation");
        assert_eq!(observation.device_id, device_id);
        assert_eq!(observation.addresses.len(), 2);
        assert_eq!(observation.method, DiscoveryMethod::Mdns);
    }

    #[test]
    fn rejects_untrusted_or_incompatible_txt_records() {
        let device_id = Uuid::new_v4();
        let properties = std::collections::HashMap::from([
            ("v".to_owned(), "2".to_owned()),
            ("id".to_owned(), device_id.to_string()),
            ("name".to_owned(), "Alice-PC".to_owned()),
            ("fp".to_owned(), "NOT-A-FINGERPRINT".to_owned()),
        ]);
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            &device_id.to_string(),
            "alice.local.",
            "192.168.1.5",
            53_318,
            properties,
        )
        .expect("service info")
        .as_resolved_service();

        assert!(matches!(
            observation_from_resolved(&info),
            Err(MdnsError::UnsupportedVersion)
        ));
    }
}
