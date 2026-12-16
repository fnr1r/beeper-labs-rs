#![cfg_attr(
    not(any(target_os = "linux", target_os = "macos")),
    expect(unused_imports)
)]

pub(super) use std::os::fd::{AsFd as _, BorrowedFd};

pub(super) use rustix::io::Errno;

pub(super) use super::{
    super::prelude::*,
    errno::{Result, ret},
};
