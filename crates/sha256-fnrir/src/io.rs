use std::io::{BufRead, BufReader, Read, Result};

use sha2::{Digest, digest::Output};

use crate::BUF_SIZE;

const fn nonempty<T>(data: &[T]) -> Option<&[T]> {
    match data {
        &[] => None,
        _ => Some(data),
    }
}

fn digest_force_read<T: Digest>(file: &mut impl Read) -> Result<Output<T>> {
    let mut buf = vec![];
    file.read_to_end(&mut buf)?;
    Ok(T::digest(buf))
}

fn digest_buf_read<T: Digest>(file: &mut impl BufRead) -> Result<Output<T>> {
    let mut hasher = T::new();
    while let Some(data) = nonempty(file.fill_buf()?) {
        hasher.update(data);
        let len = data.len();
        file.consume(len);
    }
    Ok(hasher.finalize())
}

pub(crate) trait DigestIo: Sized + Digest {
    #[inline]
    fn digest_force_read(file: &mut impl Read) -> Result<Output<Self>> {
        digest_force_read::<Self>(file)
    }
    #[inline]
    fn digest_buf_read(file: &mut impl BufRead) -> Result<Output<Self>> {
        digest_buf_read::<Self>(file)
    }
    #[inline]
    fn digest_read(file: &mut impl Read) -> Result<Output<Self>> {
        Self::digest_buf_read(&mut BufReader::with_capacity(BUF_SIZE, file))
    }
}

impl<T: Digest> DigestIo for T {}
