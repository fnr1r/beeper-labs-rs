use std::io::ErrorKind;

use thiserror::Error;

use crate::prelude::*;

pub type Result<T = (), E = StubError> = core::result::Result<T, E>;

#[derive(Debug, Clone, Copy, Error)]
#[error("unsupported")]
pub struct StubError;

impl From<StubError> for Error {
    fn from(_value: StubError) -> Self {
        ErrorKind::Unsupported.into()
    }
}

#[inline]
pub const fn unsupported_err() -> StubError {
    StubError
}
