//! can't reflink from fds on macos

use std::{ffi::OsStr, os::fd::AsFd as _};

use cfg_if::cfg_if;
use rustix::fs::CWD;
#[cfg(feature = "tracing")]
use tracing as _;

use self::{
    cfuncwrap::{clonefile, clonefileat, fclonefileat},
    oscstr::cstr,
};
use super::Result;
use crate::prelude::*;
pub use crate::stubs::{is_reflink_supported, reflink_block};

mod cfuncwrap;
mod linking;
mod oscstr;

cfg_if! {
    if #[cfg(feature = "macos_hax")] {
        mod hacky;
        pub use self::hacky::reflink_ff;
    } else {
        pub use crate::stubs::reflink_ff;
    }
}

pub fn reflink_fd(srcfd: FileRef, dstfd: DirRef, dst: &OsStr) -> Result<()> {
    let srcfd = srcfd.as_fd();
    let dstfd = dstfd.as_fd();
    let dst = cstr(dst)?;
    fclonefileat(srcfd, dstfd, dst.as_ref())
}

pub fn reflink_fp(srcfd: FileRef, dst: &Path) -> Result<()> {
    reflink_fd(srcfd, CWD, dst.as_ref())
}

pub fn reflink_dd(srcfd: DirRef, src: &OsStr, dstfd: DirRef, dst: &OsStr) -> Result<()> {
    let srcfd = srcfd.as_fd();
    let src = cstr(src)?;
    let dstfd = dstfd.as_fd();
    let dst = cstr(dst)?;
    clonefileat(srcfd, src.as_ref(), dstfd, dst.as_ref())
}

pub fn reflink_pp(src: &Path, dst: &Path) -> Result<()> {
    let src = cstr(src.as_os_str())?;
    let dst = cstr(dst.as_os_str())?;
    clonefile(src.as_ref(), dst.as_ref())
}
