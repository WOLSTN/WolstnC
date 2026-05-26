use core::ptr;

pub const MAX_ALLOCATIONS: usize = 1024;
pub const MAX_ROOTS: usize = 64;

#[repr(C)]
pub struct AllocInfo {
    ptr: *mut u8,
    size: usize,
}

pub struct SimpleGC {
    heap: *mut u8,
    heap_size: usize,
    heap_offset: usize,
    allocations: [AllocInfo; MAX_ALLOCATIONS],
    alloc_count: usize,
    roots: [*mut u8; MAX_ROOTS],
    root_count: usize,
}

impl SimpleGC {
    pub fn new(heap: *mut u8, heap_size: usize) -> Self {
        SimpleGC {
            heap,
            heap_size,
            heap_offset: 0,
            allocations: [AllocInfo { ptr: ptr::null_mut(), size: 0 }; MAX_ALLOCATIONS],
            alloc_count: 0,
            roots: [ptr::null_mut(); MAX_ROOTS],
            root_count: 0,
        }
    }

    pub fn alloc(&mut self, size: usize) -> *mut u8 {
        if self.heap_offset + size > self.heap_size {
            return ptr::null_mut();
        }
        
        if self.alloc_count >= MAX_ALLOCATIONS {
            return ptr::null_mut();
        }
        
        unsafe {
            let ptr = self.heap.add(self.heap_offset);
            core::ptr::write_bytes(ptr, 0, size);
            self.heap_offset += size;
            self.allocations[self.alloc_count] = AllocInfo { ptr, size };
            self.alloc_count += 1;
            ptr
        }
    }

    pub fn add_root(&mut self, ptr: *mut u8) -> bool {
        if self.root_count >= MAX_ROOTS {
            return false;
        }
        self.roots[self.root_count] = ptr;
        self.root_count += 1;
        true
    }

    pub fn remove_root(&mut self, ptr: *mut u8) {
        for i in 0..self.root_count {
            if self.roots[i] == ptr {
                self.roots[i] = self.roots[self.root_count - 1];
                self.root_count -= 1;
                return;
            }
        }
    }

    pub fn collect(&mut self) {
        for i in 0..self.alloc_count {
            unsafe {
                let alloc = &self.allocations[i];
                let alive = (0..self.root_count).any(|r| {
                    let root = self.roots[r];
                    root >= alloc.ptr && root < alloc.ptr.add(alloc.size)
                });
                if !alive {
                    core::ptr::write_bytes(alloc.ptr, 0xDD, alloc.size);
                }
            }
        }
    }

    pub fn heap_used(&self) -> usize {
        self.heap_offset
    }

    pub fn heap_available(&self) -> usize {
        self.heap_size - self.heap_offset
    }

    pub fn alloc_count(&self) -> usize {
        self.alloc_count
    }

    pub fn root_count(&self) -> usize {
        self.root_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_gc(size: usize) -> (SimpleGC, Vec<u8>) {
        let mut heap = vec![0u8; size];
        let gc = SimpleGC::new(heap.as_mut_ptr(), size);
        (gc, heap)
    }

    mod basic_tests {
        use super::*;

        #[test]
        fn test_new_gc() {
            let (gc, _heap) = create_test_gc(1024);
            assert_eq!(gc.heap_used(), 0);
            assert_eq!(gc.heap_available(), 1024);
            assert_eq!(gc.alloc_count(), 0);
            assert_eq!(gc.root_count(), 0);
        }

        #[test]
        fn test_alloc_basic() {
            let (mut gc, _heap) = create_test_gc(1024);
            let ptr = gc.alloc(64);
            assert!(!ptr.is_null());
            assert_eq!(gc.heap_used(), 64);
            assert_eq!(gc.alloc_count(), 1);
        }

        #[test]
        fn test_alloc_multiple() {
            let (mut gc, _heap) = create_test_gc(1024);
            let ptr1 = gc.alloc(32);
            let ptr2 = gc.alloc(64);
            let ptr3 = gc.alloc(128);
            
            assert!(!ptr1.is_null());
            assert!(!ptr2.is_null());
            assert!(!ptr3.is_null());
            
            assert_eq!(gc.heap_used(), 32 + 64 + 128);
            assert_eq!(gc.alloc_count(), 3);
        }

        #[test]
        fn test_alloc_overflow() {
            let (mut gc, _heap) = create_test_gc(128);
            let ptr1 = gc.alloc(64);
            let ptr2 = gc.alloc(64);
            let ptr3 = gc.alloc(1);
            
            assert!(!ptr1.is_null());
            assert!(!ptr2.is_null());
            assert!(ptr3.is_null());
        }

        #[test]
        fn test_alloc_zero_size() {
            let (mut gc, _heap) = create_test_gc(1024);
            let ptr = gc.alloc(0);
            assert!(!ptr.is_null());
        }
    }

    mod root_tests {
        use super::*;

        #[test]
        fn test_add_root() {
            let (mut gc, _heap) = create_test_gc(1024);
            let ptr = gc.alloc(64);
            assert!(gc.add_root(ptr));
            assert_eq!(gc.root_count(), 1);
        }

        #[test]
        fn test_add_multiple_roots() {
            let (mut gc, _heap) = create_test_gc(1024);
            let ptr1 = gc.alloc(32);
            let ptr2 = gc.alloc(64);
            let ptr3 = gc.alloc(128);
            
            assert!(gc.add_root(ptr1));
            assert!(gc.add_root(ptr2));
            assert!(gc.add_root(ptr3));
            assert_eq!(gc.root_count(), 3);
        }

        #[test]
        fn test_add_root_overflow() {
            let (mut gc, _heap) = create_test_gc(MAX_ROOTS * 8 + 1024);
            for i in 0..MAX_ROOTS {
                let ptr = gc.alloc(8);
                assert!(gc.add_root(ptr));
            }
            let extra_ptr = gc.alloc(8);
            assert!(!gc.add_root(extra_ptr));
        }

        #[test]
        fn test_remove_root() {
            let (mut gc, _heap) = create_test_gc(1024);
            let ptr = gc.alloc(64);
            assert!(gc.add_root(ptr));
            assert_eq!(gc.root_count(), 1);
            
            gc.remove_root(ptr);
            assert_eq!(gc.root_count(), 0);
        }

        #[test]
        fn test_remove_nonexistent_root() {
            let (mut gc, _heap) = create_test_gc(1024);
            gc.remove_root(ptr::null_mut());
            assert_eq!(gc.root_count(), 0);
        }
    }

    mod collect_tests {
        use super::*;

        #[test]
        fn test_collect() {
            let (mut gc, _heap) = create_test_gc(1024);
            let ptr = gc.alloc(64);
            gc.add_root(ptr);
            gc.collect();
        }

        #[test]
        fn test_collect_no_roots() {
            let (mut gc, _heap) = create_test_gc(1024);
            let _ptr = gc.alloc(64);
            gc.collect();
        }
    }

    mod boundary_tests {
        use super::*;

        #[test]
        fn test_max_allocations() {
            let (mut gc, _heap) = create_test_gc(MAX_ALLOCATIONS * 8 + 1024);
            for _ in 0..MAX_ALLOCATIONS {
                let ptr = gc.alloc(8);
                assert!(!ptr.is_null());
            }
            let extra_ptr = gc.alloc(8);
            assert!(extra_ptr.is_null());
        }

        #[test]
        fn test_heap_available() {
            let (mut gc, _heap) = create_test_gc(1024);
            assert_eq!(gc.heap_available(), 1024);
            
            gc.alloc(256);
            assert_eq!(gc.heap_available(), 768);
            
            gc.alloc(512);
            assert_eq!(gc.heap_available(), 256);
        }
    }
}
