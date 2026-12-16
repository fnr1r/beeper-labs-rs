use cfg_if::cfg_if;

mod prelude;

cfg_if! {
    if #[cfg(unix)] {
        mod unix;
        pub use self::unix::*;
    } else if #[cfg(target_os = "windows")] {
        mod windows;
        pub use self::windows::*;
    } else {
        pub use crate::stubs::{Result, *};
        #[cfg(feature = "tracing")]
        use tracing as _;
    }
}

#[cfg_attr(not(target_os = "windows"), expect(clippy::missing_const_for_fn))]
#[inline]
pub(crate) fn unsupported() -> Result {
    Err(unsupported_err())
}
