//! so I saw `Vec::map` on Zulip and thought it'd be a fun thing to implement
#![allow(
    clippy::missing_errors_doc,
    clippy::std_instead_of_alloc,
    clippy::undocumented_unsafe_blocks
)]

use core::{alloc::Layout, marker::PhantomData, mem::forget, ops::Range, ptr::null_mut};
use std::alloc::dealloc;

enum VecMapKind {
    Realloc,
    Reuse { reverse: bool },
}

const fn vec_map_determine<T, U>() -> VecMapKind {
    let srcl = Layout::new::<T>();
    let dstl = Layout::new::<U>();
    let reverse = srcl.size() < dstl.size();
    if srcl.size() == 0 || dstl.size() == 0 {
        return VecMapKind::Realloc;
    }
    if srcl.align() != dstl.align() {
        return VecMapKind::Realloc;
    }
    VecMapKind::Reuse { reverse }
}

fn vec_map_reuse_chk<T, U>(len: usize, src_cap: usize) -> Option<(bool, Layout, usize)> {
    let VecMapKind::Reuse { reverse } = (const { vec_map_determine::<T, U>() }) else {
        return None;
    };
    let srcl = Layout::new::<T>();
    let dstl = Layout::new::<U>();
    let alloc_size = src_cap.checked_mul(srcl.size())?;
    let dst_cap = alloc_size.checked_div(dstl.size())?;
    if alloc_size.checked_rem(dstl.size())? > 0 {
        return None;
    }
    if len > dst_cap {
        return None;
    }
    let vecl = Layout::array::<T>(src_cap).ok()?;
    Some((reverse, vecl, dst_cap))
}

fn vec_map_realloc<T, U>(this: Vec<T>, f: impl FnMut(T) -> U) -> Vec<U> {
    this.into_iter().map(f).collect()
}

struct VecMapReuseGuard<T, U> {
    ptr: *mut (),
    layout: Layout,
    src_range: Range<usize>,
    dst_range: Range<usize>,
    _src: PhantomData<T>,
    _dst: PhantomData<U>,
}

impl<T, U> Drop for VecMapReuseGuard<T, U> {
    fn drop(&mut self) {
        let ptr = self.ptr.cast::<T>();
        for idx in self.src_range.by_ref() {
            unsafe { ptr.add(idx).drop_in_place() };
        }
        let ptr = self.ptr.cast::<U>();
        for idx in self.dst_range.by_ref() {
            unsafe { ptr.add(idx).drop_in_place() };
        }
        if !self.ptr.is_null() && self.layout.size() > 0 {
            unsafe { dealloc(self.ptr.cast(), self.layout) };
            self.ptr = null_mut();
        }
    }
}

impl<T, U> VecMapReuseGuard<T, U> {
    const unsafe fn cast_idx<A>(&mut self, count: usize) -> *mut A {
        unsafe { self.ptr.cast::<A>().add(count) }
    }
}

unsafe fn vec_map_forward<T, U>(guard: &mut VecMapReuseGuard<T, U>, mut f: impl FnMut(T) -> U) {
    while let Some(idx) = guard.src_range.next() {
        let v = unsafe { guard.cast_idx::<T>(idx).read() };
        let v = f(v);
        unsafe { guard.cast_idx::<U>(idx).write(v) };
        guard.dst_range.end = idx + 1;
    }
}

unsafe fn vec_map_backward<T, U>(guard: &mut VecMapReuseGuard<T, U>, mut f: impl FnMut(T) -> U) {
    while let Some(idx) = guard.src_range.next_back() {
        let v = unsafe { guard.cast_idx::<T>(idx).read() };
        let v = f(v);
        unsafe { guard.cast_idx::<U>(idx).write(v) };
        guard.dst_range.start = idx;
    }
}

unsafe fn vec_map_reuse_unchecked<T, U>(
    mut this: Vec<T>,
    f: impl FnMut(T) -> U,
    reverse: bool,
    layout: Layout,
    dst_cap: usize,
) -> Vec<U> {
    let data = this.as_mut_ptr();
    let len = this.len();
    forget(this);
    let dst_placement = if reverse { len } else { 0 };
    let mut guard = VecMapReuseGuard {
        ptr: data.cast(),
        layout,
        src_range: 0..len,
        dst_range: dst_placement..dst_placement,
        _src: PhantomData::<T>,
        _dst: PhantomData::<U>,
    };
    if reverse {
        // Consume and write from `len - 1` down to `0` so `U` (larger)
        // does not overwrite unread `T` (smaller) elements ahead of it.
        unsafe { vec_map_backward(&mut guard, f) };
    } else {
        unsafe { vec_map_forward(&mut guard, f) };
    }
    forget(guard);
    unsafe { Vec::from_raw_parts(data.cast(), len, dst_cap) }
}

fn vec_map_reuse<T, U, F: FnMut(T) -> U>(this: Vec<T>, f: F) -> Result<Vec<U>, (Vec<T>, F)> {
    let src_cap = this.capacity();
    let Some((reverse, layout, dst_cap)) = vec_map_reuse_chk::<T, U>(this.len(), src_cap) else {
        return Err((this, f));
    };
    // SAFETY: `vec_map_reuse_chk` checked that the allocation can be reused
    // and returned the matching direction, layout and capacity.
    Ok(unsafe { vec_map_reuse_unchecked(this, f, reverse, layout, dst_cap) })
}

/// Converts every element of a [`Vec`] with function `f`
///
/// Unlike for `.into_iter().map(...)`, call order is unspecified.
pub fn vec_map<T, U>(this: Vec<T>, f: impl FnMut(T) -> U) -> Vec<U> {
    vec_map_reuse(this, f).unwrap_or_else(|(this, f)| vec_map_realloc(this, f))
}

pub trait VecExt<T> {
    type Output<U>;
    fn map<U>(self, f: impl FnMut(T) -> U) -> Self::Output<U>;
}

impl<T> VecExt<T> for Vec<T> {
    type Output<U> = Vec<U>;
    #[inline]
    fn map<U>(self, f: impl FnMut(T) -> U) -> Self::Output<U> {
        vec_map(self, f)
    }
}

const fn assert_reuse<T, U>() {
    let kind = vec_map_determine::<T, U>();
    assert!(matches!(kind, VecMapKind::Reuse { reverse: _ }));
}

const _: () = assert_reuse::<u8, i8>();
const _: () = assert_reuse::<u16, i16>();
const _: () = assert_reuse::<u32, i32>();
const _: () = assert_reuse::<u64, i64>();
const _: () = assert_reuse::<usize, isize>();
const _: () = assert_reuse::<Box<u8>, Box<usize>>();
