use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{Json, Router, extract::State, routing::get};
use axum_server::{Handle, tls_rustls::RustlsConfig};
use http_body_util::{BodyExt as _, Empty};
use hyper::{Request, StatusCode, body::Bytes, client::conn::http1};
use hyper_util::rt::TokioIo;
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error as RustlsError,
    ServerConfig, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime},
    server::danger::{ClientCertVerified, ClientCertVerifier},
};
use thiserror::Error;
use tokio::{net::TcpStream, runtime::Handle as TokioHandle, task::JoinHandle};
use tokio_rustls::TlsConnector;
use x509_parser::parse_x509_certificate;

use crate::protocol::{Capability, DeviceInfo, PROTOCOL_VERSION, dto::ValidationError};

use super::{DeviceIdentity, Fingerprint};

const HTTP_ALPN: &[u8] = b"http/1.1";

pub struct InfoServer {
    address: SocketAddr,
    handle: Handle<SocketAddr>,
    task: Option<JoinHandle<()>>,
}

impl InfoServer {
    pub fn start(identity: Arc<DeviceIdentity>, address: SocketAddr) -> Result<Self, TlsError> {
        let runtime = TokioHandle::try_current().map_err(|_| TlsError::RuntimeUnavailable)?;
        Self::start_on(identity, address, &runtime)
    }

    pub fn start_on(
        identity: Arc<DeviceIdentity>,
        address: SocketAddr,
        runtime: &TokioHandle,
    ) -> Result<Self, TlsError> {
        let _runtime_guard = runtime.enter();
        let listener = std::net::TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let config = RustlsConfig::from_config(Arc::new(server_config(&identity)?));
        let app = Router::new()
            .route("/v1/info", get(get_info))
            .with_state(identity);
        let handle = Handle::new();
        let server_handle = handle.clone();
        let server = axum_server::from_tcp_rustls(listener, config)?.handle(server_handle);
        let task = runtime.spawn(async move {
            if let Err(error) = server.serve(app.into_make_service()).await {
                tracing::error!(error = %error, "TLS info server stopped unexpectedly");
            }
        });

        Ok(Self {
            address,
            handle,
            task: Some(task),
        })
    }

    pub const fn address(&self) -> SocketAddr {
        self.address
    }

    pub async fn shutdown(mut self) {
        self.handle.graceful_shutdown(Some(Duration::from_secs(2)));
        if let Some(task) = self.task.take() {
            let _ = task.await;
        }
    }
}

impl Drop for InfoServer {
    fn drop(&mut self) {
        self.handle.shutdown();
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

async fn get_info(State(identity): State<Arc<DeviceIdentity>>) -> Json<DeviceInfo> {
    Json(device_info(&identity))
}

pub fn device_info(identity: &DeviceIdentity) -> DeviceInfo {
    DeviceInfo {
        protocol_version: PROTOCOL_VERSION.to_owned(),
        device_id: identity.device_id(),
        device_name: identity.device_name().to_owned(),
        platform: std::env::consts::OS.to_owned(),
        fingerprint: identity.fingerprint().to_string(),
        capabilities: vec![Capability::Upload, Capability::Resume],
    }
}

pub async fn fetch_device_info(
    address: SocketAddr,
    identity: &DeviceIdentity,
    expected_fingerprint: Option<Fingerprint>,
) -> Result<DeviceInfo, TlsError> {
    let config = client_config(identity, expected_fingerprint)?;
    let connector = TlsConnector::from(Arc::new(config));
    let stream = TcpStream::connect(address).await?;
    let server_name = ServerName::try_from("magpie.local")
        .map_err(|_| TlsError::InvalidServerName)?
        .to_owned();
    let tls_stream = connector.connect(server_name, stream).await?;
    let peer_certificate = tls_stream
        .get_ref()
        .1
        .peer_certificates()
        .and_then(|certificates| certificates.first())
        .ok_or(TlsError::MissingPeerCertificate)?;
    let transport_fingerprint = Fingerprint::from_certificate_der(peer_certificate.as_ref());

    let (mut sender, connection) = http1::handshake(TokioIo::new(tls_stream)).await?;
    tokio::spawn(async move {
        if let Err(error) = connection.await {
            tracing::debug!(error = %error, "TLS info client connection closed");
        }
    });
    let request = Request::builder()
        .method("GET")
        .uri("/v1/info")
        .header("host", "magpie.local")
        .body(Empty::<Bytes>::new())?;
    let response = sender.send_request(request).await?;
    if response.status() != StatusCode::OK {
        return Err(TlsError::UnexpectedStatus(response.status()));
    }
    let body = response.into_body().collect().await?.to_bytes();
    let info: DeviceInfo = serde_json::from_slice(&body)?;
    info.validate()?;
    if info.fingerprint != transport_fingerprint.to_string() {
        return Err(TlsError::ResponseFingerprintMismatch);
    }

    Ok(info)
}

fn server_config(identity: &DeviceIdentity) -> Result<ServerConfig, TlsError> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let verifier = Arc::new(SelfSignedClientVerifier::new(Arc::clone(&provider)));
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(verifier)
        .with_single_cert(
            vec![CertificateDer::from(identity.certificate_der().to_vec())],
            private_key(identity),
        )?;
    config.alpn_protocols = vec![HTTP_ALPN.to_vec()];
    Ok(config)
}

fn client_config(
    identity: &DeviceIdentity,
    expected_fingerprint: Option<Fingerprint>,
) -> Result<ClientConfig, TlsError> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let verifier = Arc::new(SelfSignedServerVerifier::new(
        Arc::clone(&provider),
        expected_fingerprint,
    ));
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_client_auth_cert(
            vec![CertificateDer::from(identity.certificate_der().to_vec())],
            private_key(identity),
        )?;
    config.alpn_protocols = vec![HTTP_ALPN.to_vec()];
    Ok(config)
}

fn private_key(identity: &DeviceIdentity) -> PrivateKeyDer<'static> {
    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        identity.private_key_der().to_vec(),
    ))
}

#[derive(Debug)]
struct SelfSignedClientVerifier {
    provider: Arc<CryptoProvider>,
    root_hints: Vec<DistinguishedName>,
}

impl SelfSignedClientVerifier {
    fn new(provider: Arc<CryptoProvider>) -> Self {
        Self {
            provider,
            root_hints: Vec::new(),
        }
    }
}

impl ClientCertVerifier for SelfSignedClientVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &self.root_hints
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, RustlsError> {
        verify_self_signed(end_entity, intermediates, None)?;
        Ok(ClientCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        verify_tls12_signature(
            message,
            certificate,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        verify_tls13_signature(
            message,
            certificate,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }

    fn client_auth_mandatory(&self) -> bool {
        true
    }
}

#[derive(Debug)]
struct SelfSignedServerVerifier {
    provider: Arc<CryptoProvider>,
    expected_fingerprint: Option<Fingerprint>,
}

impl SelfSignedServerVerifier {
    fn new(provider: Arc<CryptoProvider>, expected_fingerprint: Option<Fingerprint>) -> Self {
        Self {
            provider,
            expected_fingerprint,
        }
    }
}

impl ServerCertVerifier for SelfSignedServerVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, RustlsError> {
        verify_self_signed(
            end_entity,
            intermediates,
            self.expected_fingerprint.as_ref(),
        )?;
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        verify_tls12_signature(
            message,
            certificate,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, RustlsError> {
        verify_tls13_signature(
            message,
            certificate,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn verify_self_signed(
    end_entity: &CertificateDer<'_>,
    intermediates: &[CertificateDer<'_>],
    expected_fingerprint: Option<&Fingerprint>,
) -> Result<(), RustlsError> {
    if !intermediates.is_empty() {
        return Err(RustlsError::InvalidCertificate(
            CertificateError::UnknownIssuer,
        ));
    }

    let (remaining, certificate) = parse_x509_certificate(end_entity.as_ref())
        .map_err(|_| RustlsError::InvalidCertificate(CertificateError::BadEncoding))?;
    if !remaining.is_empty() || certificate.subject() != certificate.issuer() {
        return Err(RustlsError::InvalidCertificate(
            CertificateError::UnknownIssuer,
        ));
    }
    if !certificate.validity().is_valid() {
        return Err(RustlsError::InvalidCertificate(CertificateError::Expired));
    }
    certificate
        .verify_signature(None)
        .map_err(|_| RustlsError::InvalidCertificate(CertificateError::BadSignature))?;

    if let Some(expected) = expected_fingerprint {
        let actual = Fingerprint::from_certificate_der(end_entity.as_ref());
        if &actual != expected {
            return Err(RustlsError::InvalidCertificate(
                CertificateError::UnknownIssuer,
            ));
        }
    }

    Ok(())
}

#[derive(Debug, Error)]
pub enum TlsError {
    #[error("network operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("TLS operation failed: {0}")]
    Rustls(#[from] RustlsError),
    #[error("TLS server requires an async runtime")]
    RuntimeUnavailable,
    #[error("HTTP operation failed: {0}")]
    Http(#[from] hyper::Error),
    #[error("HTTP request is invalid: {0}")]
    HttpRequest(#[from] hyper::http::Error),
    #[error("JSON response is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("device information is invalid: {0}")]
    DeviceInfo(#[from] ValidationError),
    #[error("TLS server name is invalid")]
    InvalidServerName,
    #[error("TLS peer did not provide a certificate")]
    MissingPeerCertificate,
    #[error("TLS peer certificate does not match the response fingerprint")]
    ResponseFingerprintMismatch,
    #[error("TLS endpoint returned unexpected HTTP status {0}")]
    UnexpectedStatus(StatusCode),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn two_instances_exchange_info_over_tls_and_pin_identity() {
        let alice = Arc::new(DeviceIdentity::generate("Alice-PC").expect("alice identity"));
        let bob = DeviceIdentity::generate("Bob-PC").expect("bob identity");
        let server = InfoServer::start(Arc::clone(&alice), SocketAddr::from(([127, 0, 0, 1], 0)))
            .expect("TLS server");

        let bootstrap = fetch_device_info(server.address(), &bob, None)
            .await
            .expect("bootstrap info");
        assert_eq!(bootstrap.device_id, alice.device_id());
        assert_eq!(bootstrap.fingerprint, alice.fingerprint().to_string());

        let pinned = fetch_device_info(server.address(), &bob, Some(alice.fingerprint().clone()))
            .await
            .expect("pinned info");
        assert_eq!(pinned, bootstrap);

        let wrong_pin = DeviceIdentity::generate("Mallory")
            .expect("other identity")
            .fingerprint()
            .clone();
        assert!(
            fetch_device_info(server.address(), &bob, Some(wrong_pin))
                .await
                .is_err()
        );

        server.shutdown().await;
    }

    #[test]
    fn explicit_runtime_starts_the_server_from_a_sync_context() {
        let runtime = tokio::runtime::Runtime::new().expect("test runtime");
        let alice = Arc::new(DeviceIdentity::generate("Alice-PC").expect("alice identity"));
        let bob = DeviceIdentity::generate("Bob-PC").expect("bob identity");
        let server = InfoServer::start_on(
            Arc::clone(&alice),
            SocketAddr::from(([127, 0, 0, 1], 0)),
            runtime.handle(),
        )
        .expect("TLS server");

        runtime.block_on(async move {
            let info = fetch_device_info(server.address(), &bob, None)
                .await
                .expect("device info");
            assert_eq!(info.device_id, alice.device_id());
            server.shutdown().await;
        });
    }
}
