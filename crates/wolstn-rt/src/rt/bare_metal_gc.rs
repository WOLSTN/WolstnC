use core::ptr::null_mut;

const GC_HEADER_SIZE: usize = core::mem::size_of::<GCHeader>();
const MAX_ALLOCATIONS: usize = 4096;
const MAX_ROOTS: usize = 256;

#[repr(C)]
struct GCHeader {
    size: usize,
    marked: bool,
    in_use: bool,
}

impl GCHeader {
    const fn new() -> Self {
        Self {
            size: 0,
            marked: false,
            in_use: false,
        }
    }
}

struct AllocInfo {
    header_ptr: *mut GCHeader,
    user_ptr: *mut u8,
    total_size: usize,
}

impl AllocInfo {
    const fn new() -> Self {
        Self {
            header_ptr: null_mut(),
            user_ptr: null_mut(),
            total_size: 0,
        }
    }
}

pub struct SimpleGC {
    heap: *mut u8,
    heap_size: usize,
    heap_used: usize,
    allocations: [AllocInfo; MAX_ALLOCATIONS],
    alloc_count: usize,
    roots: [*mut u8; MAX_ROOTS],
    root_count: usize,
}

impl SimpleGC {
    pub const fn new(heap_size: usize) -> Self {
        Self {
            heap: null_mut(),
            heap_size,
            heap_used: 0,
            allocations: [AllocInfo::new(); MAX_ALLOCATIONS],
            alloc_count: 0,
            roots: [null_mut(); MAX_ROOTS],
            root_count: 0,
        }
    }

    pub unsafe fn init(&mut self, heap_start: *mut u8) {
        self.heap = heap_start;
        self.heap_used = 0;
        self.alloc_count = 0;
        self.root_count = 0;
    }

    pub unsafe fn alloc(&mut self, size: usize) -> *mut u8 {
        let aligned_size = (size + 7) & !7;
        let total_size = GC_HEADER_SIZE + aligned_size;

        if self.heap_used + total_size > self.heap_size {
            self.collect();
        }

        if self.heap_used + total_size > self.heap_size {
            return null_mut();
        }

        let raw = self.heap.add(self.heap_used);
        self.heap_used += total_size;

        let header = raw as *mut GCHeader;
        (*header).size = aligned_size;
        (*header).marked = false;
        (*header).in_use = true;

        let user_ptr = raw.add(GC_HEADER_SIZE);

        core::ptr::write_bytes(user_ptr, 0, aligned_size);

        if self.alloc_count < MAX_ALLOCATIONS {
            self.allocations[self.alloc_count] = AllocInfo {
                header_ptr: header,
                user_ptr,
                total_size,
            };
            self.alloc_count += 1;
        }

        user_ptr
    }

    pub unsafe fn free(&mut self, ptr: *mut u8) {
        if ptr.is_null() {
            return;
        }
        let header = ptr.sub(GC_HEADER_SIZE) as *mut GCHeader;
        (*header).in_use = false;
    }

    pub unsafe fn add_root(&mut self, ptr: *mut u8) {
        if self.root_count < MAX_ROOTS {
            self.roots[self.root_count] = ptr;
            self.root_count += 1;
        }
    }

    pub unsafe fn remove_root(&mut self, ptr: *mut u8) {
        for i in 0..self.root_count {
            if self.roots[i] == ptr {
                self.roots[i] = self.roots[self.root_count - 1];
                self.root_count -= 1;
                return;
            }
        }
    }

    pub unsafe fn collect(&mut self) {
        self.mark_phase();
        self.sweep_phase();
    }

    unsafe fn mark_phase(&mut self) {
        for i in 0..self.alloc_count {
            (*self.allocations[i].header_ptr).marked = false;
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
        let stack_top: *mut u8;
        core::arch::asm!(
            "mov {}, rsp",
            out(reg) stack_top,
            options(nostack, nomem, preserves_flags)
        );

        let stack_bottom = self.heap;
        if stack_top.is_null() || stack_bottom.is_null() {
            return;
        }

        let top = stack_top as usize;
        let bottom = stack_bottom as usize;

        let (lo, hi) = if top < bottom { (top, bottom) } else { (bottom, top) };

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
            for i in 0..self.alloc_count {
                if self.allocations[i].header_ptr == header
                    && (*header).in_use
                    && !(*header).marked
                {
                    self.mark_object(ptr);
                    return;
                }
            }
        }
    }

    unsafe fn sweep_phase(&mut self) {
        let mut write_idx = 0;
        for read_idx in 0..self.alloc_count {
            let header = self.allocations[read_idx].header_ptr;
            if (*header).marked {
                (*header).marked = false;
                if write_idx != read_idx {
                    self.allocations[write_idx] = AllocInfo {
                        header_ptr: self.allocations[read_idx].header_ptr,
                        user_ptr: self.allocations[read_idx].user_ptr,
                        total_size: self.allocations[read_idx].total_size,
                    };
                }
                write_idx += 1;
            } else {
                (*header).in_use = false;
            }
        }
        self.alloc_count = write_idx;
    }
}
