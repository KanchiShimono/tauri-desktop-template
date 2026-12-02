use std::error;

use thiserror::Error;

type BoxError = Box<dyn error::Error + Send + Sync>;

#[derive(Debug, Error)]
pub enum PortError {
    #[error("the storage is busy")]
    Busy(#[source] BoxError),

    #[error("the port operation failed")]
    Backend(#[source] BoxError),
}
