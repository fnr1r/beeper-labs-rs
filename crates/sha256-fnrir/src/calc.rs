use std::io::{BufRead, Read, Result as IoResult};

use sha2::{Digest as _, Sha256 as Sha256Raw};

use crate::{Bytes, io::DigestIo as _};

#[derive(Debug, Clone, Default)]
#[repr(transparent)]
pub(crate) struct Sha256(Sha256Raw);

#[expect(dead_code)]
impl Sha256 {
    #[inline]
    pub(crate) fn new() -> Self {
        Self(Sha256Raw::new())
    }
    #[inline]
    pub(crate) fn update(&mut self, data: impl AsRef<[u8]>) {
        self.0.update(data);
    }
    #[inline]
    pub(crate) fn finalize(self) -> Bytes {
        self.0.finalize().into()
    }
}

impl Sha256 {
    #[inline]
    pub(crate) fn digest(data: &[u8]) -> Bytes {
        Sha256Raw::digest(data).into()
    }
    #[inline]
    pub(crate) fn digest_force_read(file: &mut impl Read) -> IoResult<Bytes> {
        Sha256Raw::digest_force_read(file).map(Into::into)
    }
    #[inline]
    pub(crate) fn digest_buf_read(file: &mut impl BufRead) -> IoResult<Bytes> {
        Sha256Raw::digest_buf_read(file).map(Into::into)
    }
    #[inline]
    pub(crate) fn digest_read(file: &mut impl Read) -> IoResult<Bytes> {
        Sha256Raw::digest_read(file).map(Into::into)
    }
}
