use std::alloc::{GlobalAlloc, Layout, System};

pub struct WolstnAlloc;

unsafe impl GlobalAlloc for WolstnAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
pub static ALLOCATOR: WolstnAlloc = WolstnAlloc;
