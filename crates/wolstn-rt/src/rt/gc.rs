#[cfg(all(feature = "std", feature = "gc"))]
mod platform_gc {
    use std::alloc::{alloc as sys_alloc, dealloc as sys_dealloc, Layout};
    use std::cell::RefCell;
    use std::ptr::null_mut;

    const GC_HEADER_SIZE: usize = std::mem::size_of::<GCHeader>();
    const GC_HEADER_ALIGN: usize = std::mem::align_of::<GCHeader>();
    const MAX_ROOTS: usize = 4096;
    const ALLOC_TABLE_INIT_CAP: usize = 1024;

    #[repr(C)]
    struct GCHeader {
        size: usize,
        marked: bool,
        in_use: bool,
    }

    struct AllocEntry {
        header: *mut GCHeader,
        user_ptr: *mut u8,
        total_size: usize,
    }

    struct GCState {
        entries: Vec<AllocEntry>,
        roots: [*mut u8; MAX_ROOTS],
        root_count: usize,
        alloc_count: usize,
        total_allocated: usize,
        threshold: usize,
    }

    impl GCState {
        fn new() -> Self {
            Self {
                entries: Vec::with_capacity(ALLOC_TABLE_INIT_CAP),
                roots: [null_mut(); MAX_ROOTS],
                root_count: 0,
                alloc_count: 0,
                total_allocated: 0,
                threshold: 4 * 1024 * 1024,
            }
        }

        unsafe fn gc_alloc(&mut self, size: usize) -> *mut u8 {
            let aligned_size = (size + 7) & !7;
            let total_size = GC_HEADER_SIZE + aligned_size;

            if self.total_allocated + total_size > self.threshold {
                self.collect();
            }

            let layout = Layout::from_size_align(total_size, GC_HEADER_ALIGN.max(8))
                .unwrap_or(Layout::new::<u8>());
            let raw = sys_alloc(layout);
            if raw.is_null() {
                self.collect();
                let raw = sys_alloc(layout);
                if raw.is_null() {
                    return null_mut();
                }
                raw
            } else {
                raw
            };

            let header = raw as *mut GCHeader;
            (*header).size = aligned_size;
            (*header).marked = false;
            (*header).in_use = true;

            let user_ptr = raw.add(GC_HEADER_SIZE);

            self.entries.push(AllocEntry {
                header,
                user_ptr,
                total_size,
            });

            self.alloc_count += 1;
            self.total_allocated += total_size;

            std::ptr::write_bytes(user_ptr, 0, aligned_size);

            user_ptr
        }

        unsafe fn gc_free(&mut self, ptr: *mut u8) {
            if ptr.is_null() {
                return;
            }
            let header = ptr.sub(GC_HEADER_SIZE) as *mut GCHeader;
            (*header).in_use = false;
        }

        unsafe fn add_root(&mut self, ptr: *mut u8) {
            if self.root_count < MAX_ROOTS {
                self.roots[self.root_count] = ptr;
                self.root_count += 1;
            }
        }

        unsafe fn remove_root(&mut self, ptr: *mut u8) {
            for i in 0..self.root_count {
                if self.roots[i] == ptr {
                    self.roots[i] = self.roots[self.root_count - 1];
                    self.root_count -= 1;
                    return;
                }
            }
        }

        unsafe fn collect(&mut self) {
            self.mark_phase();
            self.sweep_phase();
        }

        unsafe fn mark_phase(&mut self) {
            for i in 0..self.entries.len() {
                (*self.entries[i].header).marked = false;
            }

            for i in 0..self.root_count {
                let root = self.roots[i];
                if !root.is_null() {
                    self.mark_object(root);
                }
            }

            self.scan_stack_roots();
        }

        unsafe fn scan_stack_roots(&mut self) {
            let stack_bottom = Self::get_stack_bottom();
            let stack_top: *mut u8;
            std::arch::asm!(
                "mov {}, rsp",
                out(reg) stack_top,
                options(nostack, nomem, preserves_flags)
            );

            if stack_top.is_null() || stack_bottom.is_null() {
                return;
            }

            let top = stack_top as usize;
            let bottom = stack_bottom as usize;

            let (lo, hi) = if top < bottom {
                (top, bottom)
            } else {
                (bottom, top)
            };

            if hi - lo > 8 * 1024 * 1024 {
                return;
            }

            let mut addr = lo;
            while addr + 8 <= hi {
                let potential_ptr = *(addr as *const usize);
                if potential_ptr > 0x10000 {
                    self.mark_object_if_valid(potential_ptr as *mut u8);
                }
                addr += 8;
            }
        }

        fn get_stack_bottom() -> *mut u8 {
            thread_local! {
                static STACK_BOTTOM: RefCell<Option<usize>> = RefCell::new(None);
            }
            STACK_BOTTOM.with(|sb| {
                let mut borrowed = sb.borrow_mut();
                if borrowed.is_none() {
                    let approx_bottom = unsafe {
                        let mut v: usize = 0;
                        std::arch::asm!(
                            "mov {}, rbp",
                            out(reg) v,
                            options(nostack, nomem, preserves_flags)
                        );
                        v + 0x100000
                    };
                    *borrowed = Some(approx_bottom);
                }
                borrowed.unwrap() as *mut u8
            })
        }

        unsafe fn mark_object(&mut self, ptr: *mut u8) {
            if ptr.is_null() {
                return;
            }
            let header_ptr = ptr.sub(GC_HEADER_SIZE) as *mut GCHeader;
            if header_ptr.is_null() {
                return;
            }
            if (*header_ptr).marked || !(*header_ptr).in_use {
                return;
            }
            (*header_ptr).marked = true;

            let obj_size = (*header_ptr).size;
            let mut offset = 0;
            while offset + 8 <= obj_size {
                let potential_ptr = *(ptr.add(offset) as *const usize);
                if potential_ptr > 0x10000 {
                    self.mark_object_if_valid(potential_ptr as *mut u8);
                }
                offset += 8;
            }
        }

        unsafe fn mark_object_if_valid(&mut self, ptr: *mut u8) {
            if ptr.is_null() {
                return;
            }
            let header_ptr = (ptr as usize).checked_sub(GC_HEADER_SIZE);
            if let Some(hp) = header_ptr {
                let header = hp as *mut GCHeader;
                for entry in &self.entries {
                    if entry.header == header && (*header).in_use && !(*header).marked {
                        self.mark_object(ptr);
                        return;
                    }
                }
            }
        }

        unsafe fn sweep_phase(&mut self) {
            let mut freed_bytes = 0usize;
            let mut i = 0;
            while i < self.entries.len() {
                let entry = &self.entries[i];
                let header = entry.header;
                if !(*header).marked {
                    let layout = Layout::from_size_align(entry.total_size, GC_HEADER_ALIGN.max(8))
                        .unwrap_or(Layout::new::<u8>());
                    sys_dealloc(header as *mut u8, layout);
                    freed_bytes += entry.total_size;
                    self.entries.swap_remove(i);
                } else {
                    (*header).marked = false;
                    i += 1;
                }
            }

            self.alloc_count = self.entries.len();
            self.total_allocated = self.total_allocated.saturating_sub(freed_bytes);

            if self.total_allocated > self.threshold / 2 {
                self.threshold = self.total_allocated * 2;
            }
        }
    }

    thread_local! {
        static GC_STATE: RefCell<GCState> = RefCell::new(GCState::new());
    }

    pub unsafe fn alloc(size: usize) -> *mut u8 {
        GC_STATE.with(|gs| gs.borrow_mut().gc_alloc(size))
    }

    pub unsafe fn free(ptr: *mut u8) {
        GC_STATE.with(|gs| gs.borrow_mut().gc_free(ptr));
    }

    pub unsafe fn add_root(ptr: *mut u8) {
        GC_STATE.with(|gs| gs.borrow_mut().add_root(ptr));
    }

    pub unsafe fn remove_root(ptr: *mut u8) {
        GC_STATE.with(|gs| gs.borrow_mut().remove_root(ptr));
    }

    pub unsafe fn collect() {
        GC_STATE.with(|gs| gs.borrow_mut().collect());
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

    pub unsafe fn add_root(ptr: *mut u8) {
        if let Some(ref mut gc) = GC_INSTANCE {
            gc.add_root(ptr)
        }
    }

    pub unsafe fn remove_root(ptr: *mut u8) {
        if let Some(ref mut gc) = GC_INSTANCE {
            gc.remove_root(ptr)
        }
    }

    pub unsafe fn collect() {
        if let Some(ref mut gc) = GC_INSTANCE {
            gc.collect()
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
    use std::alloc::{alloc as sys_alloc, dealloc as sys_dealloc, Layout};

    pub unsafe fn alloc(size: usize) -> *mut u8 {
        let layout = Layout::from_size_align(size, 8).unwrap_or(Layout::new::<u8>());
        sys_alloc(layout)
    }

    pub unsafe fn free(ptr: *mut u8) {
        if ptr.is_null() {
            return;
        }
    }

    pub unsafe fn add_root(_ptr: *mut u8) {}
    pub unsafe fn remove_root(_ptr: *mut u8) {}
    pub unsafe fn collect() {}

    pub fn init() {}
}

pub use platform_gc::{add_root, alloc, collect, free, init, remove_root};
