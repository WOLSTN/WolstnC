use core::ptr;

#[repr(C)]
pub struct Error {
    name: *mut u8,
    name_len: u64,
    message: *mut u8,
    message_len: u64,
    stack: *mut u8,
    stack_len: u64,
    code: i32,
}

#[repr(C)]
pub struct ErrorHandle {
    ptr: *mut Error,
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_new(name: *const u8, name_len: u64, message: *const u8, message_len: u64) -> *mut Error {
    let error = Box::new(Error {
        name: if !name.is_null() && name_len > 0 {
            unsafe {
                let buf = alloc::alloc::alloc(alloc::alloc::Layout::array::<u8>(name_len as usize).unwrap());
                if !buf.is_null() {
                    core::ptr::copy_nonoverlapping(name, buf, name_len as usize);
                }
                buf
            }
        } else {
            ptr::null_mut()
        },
        name_len,
        message: if !message.is_null() && message_len > 0 {
            unsafe {
                let buf = alloc::alloc::alloc(alloc::alloc::Layout::array::<u8>(message_len as usize).unwrap());
                if !buf.is_null() {
                    core::ptr::copy_nonoverlapping(message, buf, message_len as usize);
                }
                buf
            }
        } else {
            ptr::null_mut()
        },
        message_len,
        stack: ptr::null_mut(),
        stack_len: 0,
        code: 0,
    });
    Box::into_raw(error)
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_free(error: *mut Error) {
    if error.is_null() {
        return;
    }
    unsafe {
        let e = Box::from_raw(error);
        if !e.name.is_null() && e.name_len > 0 {
            alloc::alloc::dealloc(e.name, alloc::alloc::Layout::array::<u8>(e.name_len as usize).unwrap());
        }
        if !e.message.is_null() && e.message_len > 0 {
            alloc::alloc::dealloc(e.message, alloc::alloc::Layout::array::<u8>(e.message_len as usize).unwrap());
        }
        if !e.stack.is_null() && e.stack_len > 0 {
            alloc::alloc::dealloc(e.stack, alloc::alloc::Layout::array::<u8>(e.stack_len as usize).unwrap());
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_get_name(error: *const Error, out_len: *mut u64) -> *const u8 {
    if error.is_null() || out_len.is_null() {
        return ptr::null();
    }
    unsafe {
        *out_len = (*error).name_len;
        (*error).name
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_get_message(error: *const Error, out_len: *mut u64) -> *const u8 {
    if error.is_null() || out_len.is_null() {
        return ptr::null();
    }
    unsafe {
        *out_len = (*error).message_len;
        (*error).message
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_get_stack(error: *const Error, out_len: *mut u64) -> *const u8 {
    if error.is_null() || out_len.is_null() {
        return ptr::null();
    }
    unsafe {
        *out_len = (*error).stack_len;
        (*error).stack
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_set_stack(error: *mut Error, stack: *const u8, stack_len: u64) {
    if error.is_null() {
        return;
    }
    unsafe {
        let e = &mut *error;
        
        if !e.stack.is_null() && e.stack_len > 0 {
            alloc::alloc::dealloc(e.stack, alloc::alloc::Layout::array::<u8>(e.stack_len as usize).unwrap());
        }
        
        if !stack.is_null() && stack_len > 0 {
            let buf = alloc::alloc::alloc(alloc::alloc::Layout::array::<u8>(stack_len as usize).unwrap());
            if !buf.is_null() {
                core::ptr::copy_nonoverlapping(stack, buf, stack_len as usize);
                e.stack = buf;
                e.stack_len = stack_len;
            }
        } else {
            e.stack = ptr::null_mut();
            e.stack_len = 0;
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_get_code(error: *const Error) -> i32 {
    if error.is_null() {
        return 0;
    }
    unsafe {
        (*error).code
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_set_code(error: *mut Error, code: i32) {
    if error.is_null() {
        return;
    }
    unsafe {
        (*error).code = code;
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_error_to_string(error: *const Error, output: *mut u8, capacity: u64) -> u64 {
    if error.is_null() || output.is_null() || capacity == 0 {
        return 0;
    }
    
    unsafe {
        let e = &*error;
        let out = core::slice::from_raw_parts_mut(output, capacity as usize);
        let mut pos = 0;
        
        if !e.name.is_null() && e.name_len > 0 {
            let name = core::slice::from_raw_parts(e.name, e.name_len as usize);
            if pos + name.len() + 2 <= out.len() {
                out[pos..pos + name.len()].copy_from_slice(name);
                pos += name.len();
                out[pos..pos + 2].copy_from_slice(b": ");
                pos += 2;
            }
        }
        
        if !e.message.is_null() && e.message_len > 0 {
            let msg = core::slice::from_raw_parts(e.message, e.message_len as usize);
            if pos + msg.len() <= out.len() {
                out[pos..pos + msg.len()].copy_from_slice(msg);
                pos += msg.len();
            }
        }
        
        pos as u64
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_type_error_new(message: *const u8, message_len: u64) -> *mut Error {
    unsafe {
        let name = b"TypeError";
        wolstn_rt_error_new(name.as_ptr(), name.len() as u64, message, message_len)
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_reference_error_new(message: *const u8, message_len: u64) -> *mut Error {
    unsafe {
        let name = b"ReferenceError";
        wolstn_rt_error_new(name.as_ptr(), name.len() as u64, message, message_len)
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_range_error_new(message: *const u8, message_len: u64) -> *mut Error {
    unsafe {
        let name = b"RangeError";
        wolstn_rt_error_new(name.as_ptr(), name.len() as u64, message, message_len)
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_syntax_error_new(message: *const u8, message_len: u64) -> *mut Error {
    unsafe {
        let name = b"SyntaxError";
        wolstn_rt_error_new(name.as_ptr(), name.len() as u64, message, message_len)
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_uri_error_new(message: *const u8, message_len: u64) -> *mut Error {
    unsafe {
        let name = b"URIError";
        wolstn_rt_error_new(name.as_ptr(), name.len() as u64, message, message_len)
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_eval_error_new(message: *const u8, message_len: u64) -> *mut Error {
    unsafe {
        let name = b"EvalError";
        wolstn_rt_error_new(name.as_ptr(), name.len() as u64, message, message_len)
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_aggregate_error_new(messages: *const *const u8, message_lens: *const u64, count: u64) -> *mut Error {
    if messages.is_null() || message_lens.is_null() || count == 0 {
        return wolstn_rt_error_new(ptr::null(), 0, ptr::null(), 0);
    }
    
    unsafe {
        let name = b"AggregateError";
        let mut combined_len = 0;
        
        let lens = core::slice::from_raw_parts(message_lens, count as usize);
        for &len in lens {
            combined_len += len as usize + 2;
        }
        
        let mut combined = alloc::vec::Vec::with_capacity(combined_len);
        let msgs = core::slice::from_raw_parts(messages, count as usize);
        
        for (i, &msg) in msgs.iter().enumerate() {
            if i > 0 {
                combined.extend_from_slice(b", ");
            }
            if !msg.is_null() && lens[i] > 0 {
                let m = core::slice::from_raw_parts(msg, lens[i] as usize);
                combined.extend_from_slice(m);
            }
        }
        
        let result = wolstn_rt_error_new(name.as_ptr(), name.len() as u64, combined.as_ptr(), combined.len() as u64);
        combined.clear();
        result
    }
}

#[cfg(not(feature = "std"))]
extern crate alloc;
