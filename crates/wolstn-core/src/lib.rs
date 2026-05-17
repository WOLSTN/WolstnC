#![no_std]

extern crate core;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version() -> &'static str {
    VERSION
}

pub mod ops {
    pub trait Add<Rhs = Self> {
        type Output;
        fn add(self, rhs: Rhs) -> Self::Output;
    }

    pub trait Sub<Rhs = Self> {
        type Output;
        fn sub(self, rhs: Rhs) -> Self::Output;
    }

    pub trait Mul<Rhs = Self> {
        type Output;
        fn mul(self, rhs: Rhs) -> Self::Output;
    }

    pub trait Div<Rhs = Self> {
        type Output;
        fn div(self, rhs: Rhs) -> Self::Output;
    }

    pub trait Rem<Rhs = Self> {
        type Output;
        fn rem(self, rhs: Rhs) -> Self::Output;
    }

    pub trait Neg {
        type Output;
        fn neg(self) -> Self::Output;
    }

    pub trait Not {
        type Output;
        fn not(self) -> Self::Output;
    }

    pub trait BitAnd<Rhs = Self> {
        type Output;
        fn bitand(self, rhs: Rhs) -> Self::Output;
    }

    pub trait BitOr<Rhs = Self> {
        type Output;
        fn bitor(self, rhs: Rhs) -> Self::Output;
    }

    pub trait BitXor<Rhs = Self> {
        type Output;
        fn bitxor(self, rhs: Rhs) -> Self::Output;
    }

    pub trait Shl<Rhs = Self> {
        type Output;
        fn shl(self, rhs: Rhs) -> Self::Output;
    }

    pub trait Shr<Rhs = Self> {
        type Output;
        fn shr(self, rhs: Rhs) -> Self::Output;
    }
}

pub mod cmp {
    pub trait PartialEq<Rhs = Self> {
        fn eq(&self, other: &Rhs) -> bool;
        fn ne(&self, other: &Rhs) -> bool {
            !self.eq(other)
        }
    }

    pub trait Eq: PartialEq<Self> where Self: Sized {}

    pub trait PartialOrd<Rhs = Self>: PartialEq<Rhs> where Rhs: Sized {
        fn partial_cmp(&self, other: &Rhs) -> Option<Ordering>;
    }

    pub trait Ord: Eq + PartialOrd<Self> where Self: Sized {
        fn cmp(&self, other: &Self) -> Ordering;
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Ordering {
        Less,
        Equal,
        Greater,
    }
}

pub mod num {
    use core::option::Option;

    pub trait Num: Copy + PartialEq {
        fn zero() -> Self;
        fn one() -> Self;
    }

    pub trait Int: Num {
        fn min_value() -> Self;
        fn max_value() -> Self;
        fn checked_add(self, other: Self) -> Option<Self>;
        fn checked_sub(self, other: Self) -> Option<Self>;
        fn checked_mul(self, other: Self) -> Option<Self>;
        fn checked_div(self, other: Self) -> Option<Self>;
    }

    pub trait Float: Num {
        fn nan() -> Self;
        fn infinity() -> Self;
        fn is_nan(self) -> bool;
        fn is_finite(self) -> bool;
    }

    macro_rules! impl_int {
        ($($t:ty),*) => {
            $(
                impl Num for $t {
                    #[inline]
                    fn zero() -> Self { 0 }
                    #[inline]
                    fn one() -> Self { 1 }
                }

                impl Int for $t {
                    #[inline]
                    fn min_value() -> Self { <$t>::MIN }
                    #[inline]
                    fn max_value() -> Self { <$t>::MAX }
                    #[inline]
                    fn checked_add(self, other: Self) -> Option<Self> {
                        self.checked_add(other)
                    }
                    #[inline]
                    fn checked_sub(self, other: Self) -> Option<Self> {
                        self.checked_sub(other)
                    }
                    #[inline]
                    fn checked_mul(self, other: Self) -> Option<Self> {
                        self.checked_mul(other)
                    }
                    #[inline]
                    fn checked_div(self, other: Self) -> Option<Self> {
                        self.checked_div(other)
                    }
                }
            )*
        };
    }

    impl_int!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
}

pub mod ptr {
    use core::option::Option;

    #[derive(Debug, PartialEq, Eq)]
    pub struct NonNull<T>(*const T);

    impl<T> NonNull<T> {
        pub const fn new(ptr: *mut T) -> Option<Self> {
            if ptr.is_null() {
                None
            } else {
                Some(NonNull(ptr))
            }
        }

        pub const unsafe fn new_unchecked(ptr: *mut T) -> Self {
            NonNull(ptr)
        }

        pub const fn as_ptr(self) -> *mut T {
            self.0 as *mut T
        }
    }

    impl<T> Copy for NonNull<T> {}
    impl<T> Clone for NonNull<T> {
        fn clone(&self) -> Self {
            *self
        }
    }

    pub fn null<T>() -> *const T {
        core::ptr::null::<T>()
    }

    pub fn null_mut<T>() -> *mut T {
        core::ptr::null_mut::<T>()
    }
}

pub mod mem {
    pub const fn size_of<T>() -> usize {
        core::mem::size_of::<T>()
    }

    pub const fn align_of<T>() -> usize {
        core::mem::align_of::<T>()
    }

    pub fn swap<T>(x: &mut T, y: &mut T) {
        core::mem::swap(x, y)
    }

    pub fn replace<T>(dest: &mut T, src: T) -> T {
        core::mem::replace(dest, src)
    }

    pub fn forget<T>(val: T) {
        core::mem::forget(val)
    }

    pub struct ManuallyDrop<T>(pub T);

    impl<T> ManuallyDrop<T> {
        pub const fn new(value: T) -> ManuallyDrop<T> {
            ManuallyDrop(value)
        }

        pub fn into_inner(slot: ManuallyDrop<T>) -> T {
            slot.0
        }

        pub unsafe fn take(slot: &mut ManuallyDrop<T>) -> T {
            core::ptr::read(&slot.0)
        }
    }
}

pub mod str {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct WolstnStr {
        ptr: *const u8,
        len: usize,
    }

    impl WolstnStr {
        pub const fn new(s: &str) -> Self {
            WolstnStr {
                ptr: s.as_ptr(),
                len: s.len(),
            }
        }

        pub const fn len(&self) -> usize {
            self.len
        }

        pub const fn is_empty(&self) -> bool {
            self.len == 0
        }

        pub const fn as_ptr(&self) -> *const u8 {
            self.ptr
        }

        pub fn as_str(&self) -> &str {
            unsafe {
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(self.ptr, self.len))
            }
        }
    }

    impl Default for WolstnStr {
        fn default() -> Self {
            WolstnStr {
                ptr: core::ptr::null(),
                len: 0,
            }
        }
    }
}

pub mod panic {
    pub const fn panic(_msg: &str) -> ! {
        loop {}
    }

    pub const fn unreachable() -> ! {
        panic!("unreachable")
    }

    pub const fn todo() -> ! {
        panic!("not yet implemented")
    }

    pub const fn unimplemented() -> ! {
        panic!("not implemented")
    }
}

pub use ops::*;
pub use cmp::*;
pub use num::*;
pub use ptr::*;
pub use mem::*;
pub use str::WolstnStr;
pub use panic::*;

#[cfg(feature = "std")]
extern crate std;
