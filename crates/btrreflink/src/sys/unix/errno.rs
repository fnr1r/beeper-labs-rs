use core::ffi::c_int;

use errno::errno;
use rustix::io::Errno;

#[expect(clippy::absolute_paths)]
pub type Result<T = (), E = Errno> = core::result::Result<T, E>;

#[inline]
pub(crate) fn errno_last_os_error() -> Errno {
    Errno::from_raw_os_error(errno().0)
}

#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), expect(dead_code))]
#[inline]
pub(crate) fn ret(raw: c_int) -> Result<()> {
    if raw == 0 {
        Ok(())
    } else {
        Err(errno_last_os_error())
    }
}

#[inline]
pub const fn unsupported_err() -> Errno {
    Errno::NOTSUP
}
