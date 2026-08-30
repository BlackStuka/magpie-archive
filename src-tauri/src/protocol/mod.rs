pub mod dto;
pub mod error;
pub mod limits;
pub mod state;
pub mod version;

pub use dto::{Capability, DeviceInfo};
pub use error::{ApiErrorCode, ApiErrorEnvelope};
pub use state::{TransferAction, TransferState};
pub use version::{PROTOCOL_VERSION, ProtocolVersion};

#[cfg(test)]
mod bindings {
    use ts_rs::{Config, TS};

    use super::{
        dto::{
            Capability, ConfirmedFileOffset, CreateTransferRequest, CreateTransferResponse,
            DeviceInfo, FileManifest, SenderInfo,
        },
        error::{ApiError, ApiErrorCode, ApiErrorEnvelope},
        state::{TransferAction, TransferState},
        version::ProtocolVersion,
    };

    #[test]
    fn typescript_contract_matches_committed_files() {
        let config = Config::default();

        assert_binding::<Capability>(
            &config,
            include_str!("../../../src/types/generated/Capability.ts"),
        );
        assert_binding::<ConfirmedFileOffset>(
            &config,
            include_str!("../../../src/types/generated/ConfirmedFileOffset.ts"),
        );
        assert_binding::<CreateTransferRequest>(
            &config,
            include_str!("../../../src/types/generated/CreateTransferRequest.ts"),
        );
        assert_binding::<CreateTransferResponse>(
            &config,
            include_str!("../../../src/types/generated/CreateTransferResponse.ts"),
        );
        assert_binding::<DeviceInfo>(
            &config,
            include_str!("../../../src/types/generated/DeviceInfo.ts"),
        );
        assert_binding::<FileManifest>(
            &config,
            include_str!("../../../src/types/generated/FileManifest.ts"),
        );
        assert_binding::<SenderInfo>(
            &config,
            include_str!("../../../src/types/generated/SenderInfo.ts"),
        );
        assert_binding::<ApiError>(
            &config,
            include_str!("../../../src/types/generated/ApiError.ts"),
        );
        assert_binding::<ApiErrorCode>(
            &config,
            include_str!("../../../src/types/generated/ApiErrorCode.ts"),
        );
        assert_binding::<ApiErrorEnvelope>(
            &config,
            include_str!("../../../src/types/generated/ApiErrorEnvelope.ts"),
        );
        assert_binding::<TransferAction>(
            &config,
            include_str!("../../../src/types/generated/TransferAction.ts"),
        );
        assert_binding::<TransferState>(
            &config,
            include_str!("../../../src/types/generated/TransferState.ts"),
        );
        assert_binding::<ProtocolVersion>(
            &config,
            include_str!("../../../src/types/generated/ProtocolVersion.ts"),
        );
    }

    fn assert_binding<T: TS + 'static>(config: &Config, committed: &str) {
        let generated = T::export_to_string(config).expect("generate TypeScript binding");
        assert_eq!(
            without_whitespace(committed),
            without_whitespace(&generated),
            "{} binding is stale",
            T::name(config),
        );
    }

    fn without_whitespace(value: &str) -> String {
        value
            .chars()
            .filter(|character| {
                !character.is_whitespace() && *character != ',' && *character != ';'
            })
            .collect::<String>()
            .replace("=|", "=")
    }
}
