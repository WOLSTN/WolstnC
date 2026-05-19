#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(not(feature = "std"))]
use alloc::string::String;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

#[cfg(not(feature = "std"))]
mod no_std_support {
    use core::alloc::{GlobalAlloc, Layout};

    struct WolstnAllocator;

    unsafe impl GlobalAlloc for WolstnAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            extern "C" {
                fn wolstn_rt_alloc(size: u64) -> *mut u8;
            }
            wolstn_rt_alloc(layout.size() as u64)
        }

        unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
            extern "C" {
                fn wolstn_rt_free(ptr: *mut u8);
            }
            wolstn_rt_free(ptr)
        }
    }

    #[global_allocator]
    static GLOBAL_ALLOC: WolstnAllocator = WolstnAllocator;

    #[panic_handler]
    fn panic(_info: &core::panic::PanicInfo) -> ! {
        loop {}
    }
}

pub mod console;
pub mod fs;
pub mod path;
pub mod buffer;
pub mod process;
pub mod array;
pub mod json;
pub mod error;
pub mod math;
pub mod stdio;

pub use console::Console;
pub use buffer::Buffer;
pub use array::Array;
pub use math::Math;
pub use stdio::Stdio;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version() -> &'static str {
    VERSION
}

#[cfg(feature = "std")]
extern crate std;
