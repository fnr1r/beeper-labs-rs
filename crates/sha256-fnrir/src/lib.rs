#![doc = include_str!("../README.md")]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::must_use_candidate)]

#[cfg(feature = "binrw")]
pub use binrw;

pub use self::digest::Sha256Digest;

mod calc;
pub mod digest;
mod io;

type Bytes = [u8; 32];
type HexBytes = [u8; 64];

const BUF_SIZE: usize = 0x100 * 0x400;

#[cfg(feature = "binrw")]
#[macro_export]
macro_rules! brw_endian_none {
    ($name:ident) => {
        impl $crate::binrw::meta::ReadEndian for $name {
            const ENDIAN: $crate::binrw::meta::EndianKind = $crate::binrw::meta::EndianKind::None;
        }

        impl $crate::binrw::meta::WriteEndian for $name {
            const ENDIAN: $crate::binrw::meta::EndianKind = $crate::binrw::meta::EndianKind::None;
        }
    };
}
