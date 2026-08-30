use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "../../src/types/generated/")]
pub enum ApiErrorCode {
    InvalidRequest,
    InvalidToken,
    UntrustedDevice,
    IdentityChanged,
    NotFound,
    InvalidState,
    OffsetMismatch,
    LimitExceeded,
    HashMismatch,
    RateLimited,
    InsufficientStorage,
    UnsupportedVersion,
    InternalError,
}

impl ApiErrorCode {
    pub const fn status(self) -> StatusCode {
        match self {
            Self::InvalidRequest => StatusCode::BAD_REQUEST,
            Self::InvalidToken => StatusCode::UNAUTHORIZED,
            Self::UntrustedDevice | Self::IdentityChanged => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::InvalidState | Self::OffsetMismatch => StatusCode::CONFLICT,
            Self::LimitExceeded => StatusCode::PAYLOAD_TOO_LARGE,
            Self::HashMismatch => StatusCode::UNPROCESSABLE_ENTITY,
            Self::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            Self::InsufficientStorage => StatusCode::INSUFFICIENT_STORAGE,
            Self::UnsupportedVersion => StatusCode::UPGRADE_REQUIRED,
            Self::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "../../src/types/generated/")]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: String,
    pub retryable: bool,
    pub request_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "../../src/types/generated/")]
pub struct ApiErrorEnvelope {
    pub error: ApiError,
}

impl ApiErrorEnvelope {
    pub fn new(
        code: ApiErrorCode,
        message: impl Into<String>,
        retryable: bool,
        request_id: Uuid,
    ) -> Self {
        Self {
            error: ApiError {
                code,
                message: message.into(),
                retryable,
                request_id,
            },
        }
    }
}

impl IntoResponse for ApiErrorEnvelope {
    fn into_response(self) -> axum::response::Response {
        (self.error.code.status(), Json(self)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_the_network_error_contract() {
        let request_id = Uuid::nil();
        let error = ApiErrorEnvelope::new(
            ApiErrorCode::UnsupportedVersion,
            "Unsupported protocol version",
            false,
            request_id,
        );
        let value = serde_json::to_value(error).expect("serializable error");

        assert_eq!(value["error"]["code"], "unsupported_version");
        assert_eq!(value["error"]["requestId"], request_id.to_string());
    }
}
