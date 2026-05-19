#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(not(feature = "std"))]
use alloc::string::String;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

pub struct Json;

impl Json {
    pub fn parse(input: &str) -> Option<JsonValue> {
        if input.is_empty() {
            return None;
        }
        
        let bytes = input.as_bytes();
        unsafe {
            let ptr = wolstn_rt_json_parse(bytes.as_ptr(), bytes.len() as u64);
            if ptr.is_null() {
                None
            } else {
                Some(JsonValue { ptr })
            }
        }
    }

    pub fn stringify(value: &JsonValue) -> String {
        let mut buffer = [0u8; 4096];
        let len = unsafe {
            wolstn_rt_json_stringify(value.ptr, buffer.as_mut_ptr(), buffer.len() as u64)
        };
        
        if len == 0 {
            return String::new();
        }
        
        #[cfg(feature = "std")]
        {
            String::from_utf8_lossy(&buffer[..len as usize]).into_owned()
        }
        #[cfg(not(feature = "std"))]
        {
            alloc::string::String::from_utf8_lossy(&buffer[..len as usize]).into_owned()
        }
    }
}

pub struct JsonValue {
    ptr: *mut core::ffi::c_void,
}

impl JsonValue {
    pub fn is_null(&self) -> bool {
        self.kind() == JsonKind::Null
    }

    pub fn is_bool(&self) -> bool {
        self.kind() == JsonKind::Bool
    }

    pub fn is_number(&self) -> bool {
        self.kind() == JsonKind::Number
    }

    pub fn is_string(&self) -> bool {
        self.kind() == JsonKind::String
    }

    pub fn is_array(&self) -> bool {
        self.kind() == JsonKind::Array
    }

    pub fn is_object(&self) -> bool {
        self.kind() == JsonKind::Object
    }

    pub fn kind(&self) -> JsonKind {
        let kind = unsafe { wolstn_rt_json_get_kind(self.ptr) };
        match kind {
            0 => JsonKind::Null,
            1 => JsonKind::Bool,
            2 => JsonKind::Number,
            3 => JsonKind::String,
            4 => JsonKind::Array,
            5 => JsonKind::Object,
            _ => JsonKind::Null,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        if self.is_bool() {
            Some(unsafe { wolstn_rt_json_get_bool(self.ptr) })
        } else {
            None
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        if self.is_number() {
            Some(unsafe { wolstn_rt_json_get_number(self.ptr) })
        } else {
            None
        }
    }

    pub fn as_string(&self) -> Option<String> {
        if self.is_string() {
            let mut len: u64 = 0;
            let ptr = unsafe { wolstn_rt_json_get_string(self.ptr, &mut len) };
            if ptr.is_null() || len == 0 {
                return Some(String::new());
            }
            unsafe {
                let slice = core::slice::from_raw_parts(ptr, len as usize);
                Some(String::from_utf8_lossy(slice).into_owned())
            }
        } else {
            None
        }
    }
}

impl Drop for JsonValue {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe {
                wolstn_rt_json_free(self.ptr);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JsonKind {
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

extern "C" {
    fn wolstn_rt_json_parse(input: *const u8, len: u64) -> *mut core::ffi::c_void;
    fn wolstn_rt_json_free(value: *mut core::ffi::c_void);
    fn wolstn_rt_json_stringify(value: *mut core::ffi::c_void, output: *mut u8, capacity: u64) -> u64;
    fn wolstn_rt_json_get_kind(value: *mut core::ffi::c_void) -> i32;
    fn wolstn_rt_json_get_bool(value: *mut core::ffi::c_void) -> bool;
    fn wolstn_rt_json_get_number(value: *mut core::ffi::c_void) -> f64;
    fn wolstn_rt_json_get_string(value: *mut core::ffi::c_void, out_len: *mut u64) -> *const u8;
}

pub fn parse(input: &str) -> Option<JsonValue> {
    Json::parse(input)
}

pub fn stringify(value: &JsonValue) -> String {
    Json::stringify(value)
}
