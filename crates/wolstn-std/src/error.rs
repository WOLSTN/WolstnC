#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(not(feature = "std"))]
use alloc::string::String;

pub struct Error {
    ptr: *mut core::ffi::c_void,
}

impl Error {
    pub fn new(name: &str, message: &str) -> Self {
        let name_bytes = name.as_bytes();
        let msg_bytes = message.as_bytes();
        
        let ptr = unsafe {
            wolstn_rt_error_new(
                name_bytes.as_ptr(),
                name_bytes.len() as u64,
                msg_bytes.as_ptr(),
                msg_bytes.len() as u64,
            )
        };
        
        Self { ptr }
    }

    pub fn name(&self) -> String {
        let mut len: u64 = 0;
        let ptr = unsafe { wolstn_rt_error_get_name(self.ptr, &mut len) };
        if ptr.is_null() || len == 0 {
            return String::new();
        }
        unsafe {
            let slice = core::slice::from_raw_parts(ptr, len as usize);
            String::from_utf8_lossy(slice).into_owned()
        }
    }

    pub fn message(&self) -> String {
        let mut len: u64 = 0;
        let ptr = unsafe { wolstn_rt_error_get_message(self.ptr, &mut len) };
        if ptr.is_null() || len == 0 {
            return String::new();
        }
        unsafe {
            let slice = core::slice::from_raw_parts(ptr, len as usize);
            String::from_utf8_lossy(slice).into_owned()
        }
    }

    pub fn stack(&self) -> String {
        let mut len: u64 = 0;
        let ptr = unsafe { wolstn_rt_error_get_stack(self.ptr, &mut len) };
        if ptr.is_null() || len == 0 {
            return String::new();
        }
        unsafe {
            let slice = core::slice::from_raw_parts(ptr, len as usize);
            String::from_utf8_lossy(slice).into_owned()
        }
    }

    pub fn set_stack(&mut self, stack: &str) {
        let bytes = stack.as_bytes();
        unsafe {
            wolstn_rt_error_set_stack(self.ptr, bytes.as_ptr(), bytes.len() as u64);
        }
    }

    pub fn code(&self) -> i32 {
        unsafe { wolstn_rt_error_get_code(self.ptr) }
    }

    pub fn set_code(&mut self, code: i32) {
        unsafe { wolstn_rt_error_set_code(self.ptr, code); }
    }

    pub fn to_string(&self) -> String {
        let mut buffer = [0u8; 1024];
        let len = unsafe {
            wolstn_rt_error_to_string(self.ptr, buffer.as_mut_ptr(), buffer.len() as u64)
        };
        
        if len == 0 {
            return String::new();
        }
        
        String::from_utf8_lossy(&buffer[..len as usize]).into_owned()
    }
}

impl Drop for Error {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                wolstn_rt_error_free(self.ptr);
            }
        }
    }
}

pub struct TypeError;

impl TypeError {
    pub fn new(message: &str) -> Error {
        let bytes = message.as_bytes();
        let ptr = unsafe { wolstn_rt_type_error_new(bytes.as_ptr(), bytes.len() as u64) };
        Error { ptr }
    }
}

pub struct ReferenceError;

impl ReferenceError {
    pub fn new(message: &str) -> Error {
        let bytes = message.as_bytes();
        let ptr = unsafe { wolstn_rt_reference_error_new(bytes.as_ptr(), bytes.len() as u64) };
        Error { ptr }
    }
}

pub struct RangeError;

impl RangeError {
    pub fn new(message: &str) -> Error {
        let bytes = message.as_bytes();
        let ptr = unsafe { wolstn_rt_range_error_new(bytes.as_ptr(), bytes.len() as u64) };
        Error { ptr }
    }
}

pub struct SyntaxError;

impl SyntaxError {
    pub fn new(message: &str) -> Error {
        let bytes = message.as_bytes();
        let ptr = unsafe { wolstn_rt_syntax_error_new(bytes.as_ptr(), bytes.len() as u64) };
        Error { ptr }
    }
}

pub struct URIError;

impl URIError {
    pub fn new(message: &str) -> Error {
        let bytes = message.as_bytes();
        let ptr = unsafe { wolstn_rt_uri_error_new(bytes.as_ptr(), bytes.len() as u64) };
        Error { ptr }
    }
}

pub struct EvalError;

impl EvalError {
    pub fn new(message: &str) -> Error {
        let bytes = message.as_bytes();
        let ptr = unsafe { wolstn_rt_eval_error_new(bytes.as_ptr(), bytes.len() as u64) };
        Error { ptr }
    }
}

extern "C" {
    fn wolstn_rt_error_new(name: *const u8, name_len: u64, message: *const u8, message_len: u64) -> *mut core::ffi::c_void;
    fn wolstn_rt_error_free(error: *mut core::ffi::c_void);
    fn wolstn_rt_error_get_name(error: *mut core::ffi::c_void, out_len: *mut u64) -> *const u8;
    fn wolstn_rt_error_get_message(error: *mut core::ffi::c_void, out_len: *mut u64) -> *const u8;
    fn wolstn_rt_error_get_stack(error: *mut core::ffi::c_void, out_len: *mut u64) -> *const u8;
    fn wolstn_rt_error_set_stack(error: *mut core::ffi::c_void, stack: *const u8, stack_len: u64);
    fn wolstn_rt_error_get_code(error: *mut core::ffi::c_void) -> i32;
    fn wolstn_rt_error_set_code(error: *mut core::ffi::c_void, code: i32);
    fn wolstn_rt_error_to_string(error: *mut core::ffi::c_void, output: *mut u8, capacity: u64) -> u64;
    
    fn wolstn_rt_type_error_new(message: *const u8, message_len: u64) -> *mut core::ffi::c_void;
    fn wolstn_rt_reference_error_new(message: *const u8, message_len: u64) -> *mut core::ffi::c_void;
    fn wolstn_rt_range_error_new(message: *const u8, message_len: u64) -> *mut core::ffi::c_void;
    fn wolstn_rt_syntax_error_new(message: *const u8, message_len: u64) -> *mut core::ffi::c_void;
    fn wolstn_rt_uri_error_new(message: *const u8, message_len: u64) -> *mut core::ffi::c_void;
    fn wolstn_rt_eval_error_new(message: *const u8, message_len: u64) -> *mut core::ffi::c_void;
}
