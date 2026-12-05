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

pub(crate) mod errno;
pub mod fcntls;
