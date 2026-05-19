use core::ptr;

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(not(feature = "std"))]
use alloc::alloc::{alloc, dealloc, Layout};

#[repr(C)]
pub struct ArrayIterator {
    data_ptr: *const u8,
    elem_count: u64,
    current_index: u64,
}

#[no_mangle]
pub extern "C" fn wolstn_rt_iter_keys(obj_ptr: *const u8, obj_len: u64) -> *mut ArrayIterator {
    unsafe {
        let iter = alloc(Layout::new::<ArrayIterator>()) as *mut ArrayIterator;
        if iter.is_null() {
            return ptr::null_mut();
        }
        
        (*iter).data_ptr = obj_ptr;
        (*iter).elem_count = obj_len;
        (*iter).current_index = 0;
        
        iter
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_iter_values(obj_ptr: *const u8, obj_len: u64) -> *mut ArrayIterator {
    unsafe {
        let iter = alloc(Layout::new::<ArrayIterator>()) as *mut ArrayIterator;
        if iter.is_null() {
            return ptr::null_mut();
        }
        
        (*iter).data_ptr = obj_ptr;
        (*iter).elem_count = obj_len;
        (*iter).current_index = 0;
        
        iter
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_iter_has_next(iter: *const ArrayIterator) -> i64 {
    if iter.is_null() {
        return 0;
    }
    
    unsafe {
        if (*iter).current_index < (*iter).elem_count {
            1
        } else {
            0
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_iter_next(iter: *mut ArrayIterator) -> f64 {
    if iter.is_null() {
        return 0.0;
    }
    
    unsafe {
        if (*iter).current_index < (*iter).elem_count {
            let idx = (*iter).current_index as usize;
            (*iter).current_index += 1;
            
            if (*iter).data_ptr.is_null() {
                return 0.0;
            }
            
            let elem_ptr = (*iter).data_ptr.add(16 + idx * 8) as *const f64;
            *elem_ptr
        } else {
            0.0
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_iter_free(iter: *mut ArrayIterator) {
    if iter.is_null() {
        return;
    }
    
    unsafe {
        dealloc(iter as *mut u8, Layout::new::<ArrayIterator>());
    }
}
