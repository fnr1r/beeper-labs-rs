use core::ffi::c_int;

use errno::errno;
use rustix::io::Errno;

#[expect(clippy::absolute_paths)]
pub(crate) type Result<T = (), E = Errno> = core::result::Result<T, E>;

#[inline]
fn errno_last_os_error() -> Errno {
    Errno::from_raw_os_error(errno().0)
}

#[inline]
pub(crate) fn ret(raw: c_int) -> Result<()> {
    if raw == 0 {
        Ok(())
    } else {
        Err(errno_last_os_error())
    }
}
