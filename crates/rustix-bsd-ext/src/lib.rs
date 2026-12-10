#![cfg(any(
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly",
    target_os = "macos",
))]
#![allow(
    clippy::missing_errors_doc,
    clippy::std_instead_of_alloc,
    clippy::undocumented_unsafe_blocks
)]

#[cfg(not(any(target_os = "netbsd", target_os = "macos")))]
use libc as _;

#[cfg_attr(not(any(target_os = "netbsd", target_os = "macos")), expect(dead_code))]
pub(crate) mod errno;
pub mod fcntls;
