use figures::{custody::CustodyError, protocol::Refusal};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeeperError {
    #[error(transparent)]
    Refused(#[from] Refusal),
    #[error("database failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("stored data is unreadable: {0}")]
    Format(#[from] serde_json::Error),
}

impl From<CustodyError> for KeeperError {
    fn from(error: CustodyError) -> Self {
        Self::Refused(error.into())
    }
}

pub type Result<T> = std::result::Result<T, KeeperError>;
