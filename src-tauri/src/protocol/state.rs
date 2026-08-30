use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "../../src/types/generated/")]
pub enum TransferState {
    Pending,
    Accepted,
    Transferring,
    Rejected,
    Cancelled,
    Expired,
    Failed,
    Completed,
}

impl TransferState {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Rejected | Self::Cancelled | Self::Expired | Self::Failed | Self::Completed
        )
    }

    pub const fn allows_upload(self) -> bool {
        matches!(self, Self::Accepted | Self::Transferring)
    }

    pub fn transition(self, action: TransferAction) -> Result<Self, StateTransitionError> {
        let next = match (self, action) {
            (Self::Pending, TransferAction::Accept) => Self::Accepted,
            (Self::Pending, TransferAction::Reject) => Self::Rejected,
            (Self::Pending | Self::Accepted, TransferAction::Expire) => Self::Expired,
            (Self::Accepted, TransferAction::StartTransfer) => Self::Transferring,
            (Self::Accepted | Self::Transferring, TransferAction::Cancel) => Self::Cancelled,
            (Self::Transferring, TransferAction::Fail) => Self::Failed,
            (Self::Transferring, TransferAction::Complete) => Self::Completed,
            _ => {
                return Err(StateTransitionError {
                    state: self,
                    action,
                });
            }
        };

        Ok(next)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export_to = "../../src/types/generated/")]
pub enum TransferAction {
    Accept,
    Reject,
    StartTransfer,
    Cancel,
    Expire,
    Fail,
    Complete,
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("action {action:?} is not allowed while transfer is {state:?}")]
pub struct StateTransitionError {
    pub state: TransferState,
    pub action: TransferAction,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_happy_path() {
        let accepted = TransferState::Pending
            .transition(TransferAction::Accept)
            .expect("pending can be accepted");
        let transferring = accepted
            .transition(TransferAction::StartTransfer)
            .expect("accepted can start");
        let completed = transferring
            .transition(TransferAction::Complete)
            .expect("transferring can complete");

        assert_eq!(completed, TransferState::Completed);
        assert!(completed.is_terminal());
    }

    #[test]
    fn terminal_states_never_transition() {
        let terminal_states = [
            TransferState::Rejected,
            TransferState::Cancelled,
            TransferState::Expired,
            TransferState::Failed,
            TransferState::Completed,
        ];
        let actions = [
            TransferAction::Accept,
            TransferAction::Reject,
            TransferAction::StartTransfer,
            TransferAction::Cancel,
            TransferAction::Expire,
            TransferAction::Fail,
            TransferAction::Complete,
        ];

        for state in terminal_states {
            for action in actions {
                assert!(
                    state.transition(action).is_err(),
                    "{state:?} accepted {action:?}"
                );
            }
        }
    }

    #[test]
    fn only_active_upload_states_allow_content() {
        for state in [
            TransferState::Pending,
            TransferState::Rejected,
            TransferState::Cancelled,
            TransferState::Expired,
            TransferState::Failed,
            TransferState::Completed,
        ] {
            assert!(!state.allows_upload());
        }
        assert!(TransferState::Accepted.allows_upload());
        assert!(TransferState::Transferring.allows_upload());
    }
}
