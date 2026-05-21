use core::ptr::null_mut;

const MAX_ALLOCATIONS: usize = 4096;

struct AllocInfo {
    ptr: *mut u8,
    size: usize,
    marked: bool,
    in_use: bool,
}

impl AllocInfo {
    const fn new() -> Self {
        Self {
            ptr: null_mut(),
            size: 0,
            marked: false,
            in_use: false,
        }
    }
}

pub struct SimpleGC {
    heap: *mut u8,
    heap_size: usize,
    heap_used: usize,
    allocations: [AllocInfo; MAX_ALLOCATIONS],
    alloc_count: usize,
}

impl SimpleGC {
    pub const fn new(heap_size: usize) -> Self {
        Self {
            heap: null_mut(),
            heap_size,
            heap_used: 0,
            allocations: [AllocInfo::new(); MAX_ALLOCATIONS],
            alloc_count: 0,
        }
    }

    pub unsafe fn init(&mut self, heap_start: *mut u8) {
        self.heap = heap_start;
        self.heap_used = 0;
        self.alloc_count = 0;
    }

    pub unsafe fn alloc(&mut self, size: usize) -> *mut u8 {
        let aligned_size = (size + 7) & !7;

        if self.heap_used + aligned_size > self.heap_size {
            self.collect();
        }

        if self.heap_used + aligned_size > self.heap_size {
            return null_mut();
        }

        let ptr = self.heap.add(self.heap_used);
        self.heap_used += aligned_size;

        if self.alloc_count < MAX_ALLOCATIONS {
            self.allocations[self.alloc_count] = AllocInfo {
                ptr,
                size: aligned_size,
                marked: false,
                in_use: true,
            };
            self.alloc_count += 1;
        }

        ptr
    }

    pub unsafe fn free(&mut self, ptr: *mut u8) {
        for info in &mut self.allocations[..self.alloc_count] {
            if info.ptr == ptr && info.in_use {
                info.in_use = false;
                break;
            }
        }
    }

    pub unsafe fn collect(&mut self) {
        self.mark_phase();
        self.sweep_phase();
    }

    unsafe fn mark_phase(&mut self) {
        // 简化：标记所有在使用的对象
        // 实际实现需要从根集（栈、全局变量）开始遍历
        for info in &mut self.allocations[..self.alloc_count] {
            if info.in_use {
                info.marked = true;
            }
        }
    }

    unsafe fn sweep_phase(&mut self) {
        for info in &mut self.allocations[..self.alloc_count] {
            if !info.marked && info.in_use {
                info.in_use = false;
            }
            info.marked = false;
        }
    }
}
