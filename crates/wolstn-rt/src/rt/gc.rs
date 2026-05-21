#[cfg(all(feature = "std", feature = "gc"))]
mod platform_gc {
    use std::alloc::{alloc as sys_alloc, Layout};

    pub unsafe fn alloc(size: usize) -> *mut u8 {
        let layout = Layout::from_size_align(size, 8).unwrap_or(Layout::new::<u8>());
        sys_alloc(layout)
    }

    pub unsafe fn free(_ptr: *mut u8) {
        // 简化实现：不释放内存
        // 实际 GC 实现会自动回收
    }

    pub fn init() {}
}

#[cfg(all(not(feature = "std"), feature = "gc"))]
mod platform_gc {
    use crate::rt::bare_metal_gc::SimpleGC;

    static mut GC_INSTANCE: Option<SimpleGC> = None;

    pub unsafe fn alloc(size: usize) -> *mut u8 {
        if let Some(ref mut gc) = GC_INSTANCE {
            gc.alloc(size)
        } else {
            core::ptr::null_mut()
        }
    }

    pub unsafe fn free(ptr: *mut u8) {
        if let Some(ref mut gc) = GC_INSTANCE {
            gc.free(ptr)
        }
    }

    pub fn init() {
        unsafe {
            GC_INSTANCE = Some(SimpleGC::new(1024 * 1024));
        }
    }
}

#[cfg(not(feature = "gc"))]
mod platform_gc {
    use std::alloc::{alloc as sys_alloc, Layout};

    pub unsafe fn alloc(size: usize) -> *mut u8 {
        let layout = Layout::from_size_align(size, 8).unwrap_or(Layout::new::<u8>());
        sys_alloc(layout)
    }

    pub unsafe fn free(_ptr: *mut u8) {
        // 简化实现：不释放内存
    }

    pub fn init() {}
}

pub use platform_gc::{alloc, free, init};
