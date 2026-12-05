use core::{ffi::CStr, mem::MaybeUninit};
use std::{
    ffi::CString,
    os::fd::{AsFd, AsRawFd as _, BorrowedFd},
};

use libc::{F_GETPATH, MAXPATHLEN, fcntl};

use crate::errno::{Result, ret};

const BUF_SIZE: usize = MAXPATHLEN as usize;

type UBuf = [MaybeUninit<u8>; BUF_SIZE];

fn fcntl_getpath_buf<'a>(fd: BorrowedFd<'_>, buf: &'a mut UBuf) -> Result<&'a CStr> {
    let fd = fd.as_raw_fd();
    let cmd = F_GETPATH;
    ret(unsafe { fcntl(fd, cmd, buf.as_mut_ptr()) })?;
    Ok(unsafe { CStr::from_ptr(buf.as_ptr().cast()) })
}

#[inline]
fn fcntl_getpath_with<T>(fd: BorrowedFd<'_>, f: impl FnOnce(&CStr) -> T) -> Result<T> {
    let mut buf: UBuf = MaybeUninit::uninit().into();
    fcntl_getpath_buf(fd, &mut buf).map(f)
}

fn fcntl_getpath_inner(fd: BorrowedFd<'_>) -> Result<CString> {
    fcntl_getpath_with(fd, CStr::to_owned)
}

#[inline]
pub fn fcntl_getpath(fd: impl AsFd) -> Result<CString> {
    fcntl_getpath_inner(fd.as_fd())
}
