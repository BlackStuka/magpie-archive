#![allow(linker_messages)]

use magpie_lib::protocol::{
    DeviceInfo,
    dto::CreateTransferRequest,
    error::{ApiErrorCode, ApiErrorEnvelope},
};

#[test]
fn rust_accepts_the_shared_device_info_vector() {
    let source = include_str!("fixtures/protocol/v1/device-info.json");
    let info: DeviceInfo = serde_json::from_str(source).expect("valid device info vector");

    assert_eq!(info.protocol_version, "1.0");
    assert_eq!(info.capabilities.len(), 2);
    assert_eq!(
        serde_json::to_value(&info).expect("serializable vector"),
        serde_json::from_str::<serde_json::Value>(source).expect("valid JSON"),
    );
}

#[test]
fn rust_validates_the_shared_transfer_vector() {
    let source = include_str!("fixtures/protocol/v1/create-transfer.json");
    let request: CreateTransferRequest =
        serde_json::from_str(source).expect("valid transfer vector");

    request.validate().expect("protocol-valid transfer vector");
}

#[test]
fn rust_accepts_the_shared_error_vector() {
    let source = include_str!("fixtures/protocol/v1/unsupported-version-error.json");
    let error: ApiErrorEnvelope = serde_json::from_str(source).expect("valid error vector");

    assert_eq!(error.error.code, ApiErrorCode::UnsupportedVersion);
    assert!(!error.error.retryable);
}
