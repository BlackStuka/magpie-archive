use std::{net::SocketAddr, sync::Arc};

use tauri::AppHandle;
use thiserror::Error;

use crate::{
    discovery::DiscoveryService,
    security::{
        DeviceIdentity, SystemSecretStore,
        identity::IdentityError,
        secret_store::SecretStoreError,
        tls::{InfoServer, TlsError},
    },
};

const DEFAULT_PORT: u16 = 53_318;
const CREDENTIAL_SERVICE: &str = "io.magpie.desktop";

pub(crate) struct SecurityRuntime {
    identity: Arc<DeviceIdentity>,
    discovery: DiscoveryService,
    server: InfoServer,
}

impl SecurityRuntime {
    pub(crate) fn initialize(app: AppHandle) -> Result<Self, RuntimeError> {
        let store = SystemSecretStore::new(CREDENTIAL_SERVICE)?;
        // Credential Manager is a synchronous OS API and startup cannot expose
        // network identity until this operation has completed.
        let identity = Arc::new(DeviceIdentity::load_or_create(&store, &device_name())?);
        let async_runtime = tauri::async_runtime::handle();
        let preferred = SocketAddr::from(([0, 0, 0, 0], DEFAULT_PORT));
        let server = InfoServer::start_on(Arc::clone(&identity), preferred, async_runtime.inner())
            .or_else(|error| {
                tracing::warn!(error = %error, "default port unavailable; selecting an ephemeral port");
                InfoServer::start_on(
                    Arc::clone(&identity),
                    SocketAddr::from(([0, 0, 0, 0], 0)),
                    async_runtime.inner(),
                )
            })?;
        let discovery = DiscoveryService::start(
            app,
            Arc::clone(&identity),
            server.address().port(),
            async_runtime.inner(),
        );

        Ok(Self {
            identity,
            discovery,
            server,
        })
    }

    pub(crate) fn identity(&self) -> &DeviceIdentity {
        &self.identity
    }

    pub(crate) const fn service_port(&self) -> u16 {
        self.server.address().port()
    }

    pub(crate) const fn discovery(&self) -> &DiscoveryService {
        &self.discovery
    }
}

fn device_name() -> String {
    let candidate = std::env::var("COMPUTERNAME")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "Magpie Device".to_owned());
    if candidate.len() <= 64 {
        return candidate;
    }

    candidate
        .char_indices()
        .take_while(|(index, character)| index + character.len_utf8() <= 64)
        .map(|(_, character)| character)
        .collect()
}

#[derive(Debug, Error)]
pub(crate) enum RuntimeError {
    #[error(transparent)]
    SecretStore(#[from] SecretStoreError),
    #[error(transparent)]
    Identity(#[from] IdentityError),
    #[error(transparent)]
    Tls(#[from] TlsError),
}
