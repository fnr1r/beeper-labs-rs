use core::mem::forget;
use std::os::fd::{AsFd as _, AsRawFd as _, FromRawFd as _, OwnedFd};

use rustix::{
    fs::{CWD, Mode, OFlags, fcntl_getfl, open, unlink},
    io::dup2,
};
use rustix_bsd_ext::fcntls::fcntl_getpath;

use super::{Result, cfuncwrap::fclonefileat};
use crate::prelude::*;

/// Hacky way to implement fd-to-fd reflink on macos
pub fn reflink_ff(src: FileRef, dst: FileRef) -> Result {
    let dst_fd = dst.as_fd();
    let dst_path = fcntl_getpath(dst_fd)?;
    let mut oflags = fcntl_getfl(dst_fd)?;
    oflags.set(OFlags::CREATE | OFlags::TRUNC | OFlags::EXCL, false);

    unlink(&dst_path)?;
    fclonefileat(src.as_fd(), CWD, &dst_path)?;

    let dst_fd_new = open(dst_path, oflags, Mode::empty())?;
    let mut dst_fd_old = unsafe { OwnedFd::from_raw_fd(dst.as_raw_fd()) };
    dup2(dst_fd_new, &mut dst_fd_old)?;
    forget(dst_fd_old);

    Ok(())
}
