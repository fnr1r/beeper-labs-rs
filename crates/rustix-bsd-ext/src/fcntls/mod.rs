#[cfg(any(target_os = "netbsd", target_os = "macos"))]
pub use self::getpath::fcntl_getpath;

#[cfg(any(target_os = "netbsd", target_os = "macos"))]
mod getpath;
