use core::ptr;
use core::mem::ManuallyDrop;

#[repr(C)]
pub struct JsonValue {
    kind: JsonKind,
    data: JsonData,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum JsonKind {
    Null = 0,
    Bool = 1,
    Number = 2,
    String = 3,
    Array = 4,
    Object = 5,
}

#[repr(C)]
pub union JsonData {
    bool_val: bool,
    num_val: f64,
    str_val: ManuallyDrop<JsonString>,
    array_val: ManuallyDrop<JsonArray>,
    object_val: ManuallyDrop<JsonObject>,
}

#[repr(C)]
pub struct JsonString {
    ptr: *mut u8,
    len: u64,
    capacity: u64,
}

#[repr(C)]
pub struct JsonArray {
    items: *mut JsonValue,
    count: u64,
    capacity: u64,
}

#[repr(C)]
pub struct JsonObject {
    entries: *mut JsonEntry,
    count: u64,
    capacity: u64,
}

#[repr(C)]
pub struct JsonEntry {
    key: *mut u8,
    key_len: u64,
    value: JsonValue,
}

#[no_mangle]
pub extern "C" fn wolstn_rt_json_parse(input: *const u8, len: u64) -> *mut JsonValue {
    if input.is_null() || len == 0 {
        return ptr::null_mut();
    }
    
    unsafe {
        let slice = core::slice::from_raw_parts(input, len as usize);
        match parse_json_value(slice) {
            Some((value, _)) => {
                let boxed = Box::new(value);
                Box::into_raw(boxed)
            }
            None => ptr::null_mut(),
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_json_free(value: *mut JsonValue) {
    if value.is_null() {
        return;
    }
    unsafe {
        let v = Box::from_raw(value);
        free_json_value(*v);
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_json_stringify(value: *const JsonValue, output: *mut u8, capacity: u64) -> u64 {
    if value.is_null() || output.is_null() || capacity == 0 {
        return 0;
    }
    
    unsafe {
        let out = core::slice::from_raw_parts_mut(output, capacity as usize);
        stringify_json_value(&*value, out)
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_json_get_kind(value: *const JsonValue) -> i32 {
    if value.is_null() {
        return JsonKind::Null as i32;
    }
    unsafe {
        (*value).kind as i32
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_json_get_bool(value: *const JsonValue) -> bool {
    if value.is_null() {
        return false;
    }
    unsafe {
        if (*value).kind == JsonKind::Bool {
            (*value).data.bool_val
        } else {
            false
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_json_get_number(value: *const JsonValue) -> f64 {
    if value.is_null() {
        return 0.0;
    }
    unsafe {
        if (*value).kind == JsonKind::Number {
            (*value).data.num_val
        } else {
            0.0
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_json_get_string(value: *const JsonValue, out_len: *mut u64) -> *const u8 {
    if value.is_null() || out_len.is_null() {
        return ptr::null();
    }
    unsafe {
        if (*value).kind == JsonKind::String {
            let s = &(*value).data.str_val;
            *out_len = s.len;
            s.ptr
        } else {
            ptr::null()
        }
    }
}

unsafe fn parse_json_value(input: &[u8]) -> Option<(JsonValue, usize)> {
    let mut pos = 0;
    skip_whitespace(input, &mut pos);
    
    if pos >= input.len() {
        return None;
    }
    
    match input[pos] {
        b'n' => {
            if input[pos..].starts_with(b"null") {
                Some((JsonValue { kind: JsonKind::Null, data: JsonData { bool_val: false } }, pos + 4))
            } else {
                None
            }
        }
        b't' => {
            if input[pos..].starts_with(b"true") {
                Some((JsonValue { kind: JsonKind::Bool, data: JsonData { bool_val: true } }, pos + 4))
            } else {
                None
            }
        }
        b'f' => {
            if input[pos..].starts_with(b"false") {
                Some((JsonValue { kind: JsonKind::Bool, data: JsonData { bool_val: false } }, pos + 5))
            } else {
                None
            }
        }
        b'"' => parse_json_string(input, pos),
        b'[' => parse_json_array(input, pos),
        b'{' => parse_json_object(input, pos),
        b'-' | b'0'..=b'9' => parse_json_number(input, pos),
        _ => None,
    }
}

unsafe fn parse_json_string(input: &[u8], start: usize) -> Option<(JsonValue, usize)> {
    if start >= input.len() || input[start] != b'"' {
        return None;
    }
    
    let mut pos = start + 1;
    let mut len = 0;
    
    while pos < input.len() && input[pos] != b'"' {
        if input[pos] == b'\\' {
            pos += 2;
        } else {
            pos += 1;
        }
        len += 1;
    }
    
    if pos >= input.len() {
        return None;
    }
    
    let str_start = start + 1;
    let str_end = pos;
    pos += 1;
    
    let str_data = alloc::alloc::alloc(alloc::alloc::Layout::array::<u8>(len).ok()?);
    if str_data.is_null() {
        return None;
    }
    core::ptr::copy_nonoverlapping(input[str_start..str_end].as_ptr(), str_data, len);
    
    Some((JsonValue {
        kind: JsonKind::String,
        data: JsonData {
            str_val: ManuallyDrop::new(JsonString {
                ptr: str_data,
                len: len as u64,
                capacity: len as u64,
            }),
        },
    }, pos))
}

unsafe fn parse_json_number(input: &[u8], start: usize) -> Option<(JsonValue, usize)> {
    let mut pos = start;
    let start_pos = pos;
    
    if pos < input.len() && input[pos] == b'-' {
        pos += 1;
    }
    
    while pos < input.len() && input[pos].is_ascii_digit() {
        pos += 1;
    }
    
    if pos < input.len() && input[pos] == b'.' {
        pos += 1;
        while pos < input.len() && input[pos].is_ascii_digit() {
            pos += 1;
        }
    }
    
    if pos < input.len() && (input[pos] == b'e' || input[pos] == b'E') {
        pos += 1;
        if pos < input.len() && (input[pos] == b'+' || input[pos] == b'-') {
            pos += 1;
        }
        while pos < input.len() && input[pos].is_ascii_digit() {
            pos += 1;
        }
    }
    
    let num_str = core::str::from_utf8_unchecked(&input[start_pos..pos]);
    let num: f64 = num_str.parse().ok()?;
    
    Some((JsonValue {
        kind: JsonKind::Number,
        data: JsonData { num_val: num },
    }, pos))
}

unsafe fn parse_json_array(input: &[u8], start: usize) -> Option<(JsonValue, usize)> {
    if start >= input.len() || input[start] != b'[' {
        return None;
    }
    
    let mut pos = start + 1;
    skip_whitespace(input, &mut pos);
    
    let mut items: alloc::vec::Vec<JsonValue> = alloc::vec::Vec::new();
    
    if pos < input.len() && input[pos] != b']' {
        loop {
            let (value, new_pos) = parse_json_value(input)?;
            pos = new_pos;
            skip_whitespace(input, &mut pos);
            items.push(value);
            
            if pos >= input.len() {
                return None;
            }
            
            if input[pos] == b']' {
                break;
            }
            
            if input[pos] != b',' {
                return None;
            }
            pos += 1;
            skip_whitespace(input, &mut pos);
        }
    }
    
    if pos >= input.len() || input[pos] != b']' {
        return None;
    }
    pos += 1;
    
    let count = items.len() as u64;
    let capacity = items.capacity() as u64;
    let ptr = items.as_mut_ptr();
    core::mem::forget(items);
    
    Some((JsonValue {
        kind: JsonKind::Array,
        data: JsonData {
            array_val: ManuallyDrop::new(JsonArray {
                items: ptr,
                count,
                capacity,
            }),
        },
    }, pos))
}

unsafe fn parse_json_object(input: &[u8], start: usize) -> Option<(JsonValue, usize)> {
    if start >= input.len() || input[start] != b'{' {
        return None;
    }
    
    let mut pos = start + 1;
    skip_whitespace(input, &mut pos);
    
    let mut entries: alloc::vec::Vec<JsonEntry> = alloc::vec::Vec::new();
    
    if pos < input.len() && input[pos] != b'}' {
        loop {
            let (key_val, new_pos) = parse_json_string(input, pos)?;
            pos = new_pos;
            skip_whitespace(input, &mut pos);
            
            if pos >= input.len() || input[pos] != b':' {
                return None;
            }
            pos += 1;
            skip_whitespace(input, &mut pos);
            
            let (value, new_pos) = parse_json_value(input)?;
            pos = new_pos;
            skip_whitespace(input, &mut pos);
            
            let key_ptr = key_val.data.str_val.ptr;
            let key_len = key_val.data.str_val.len;
            
            entries.push(JsonEntry {
                key: key_ptr,
                key_len,
                value,
            });
            
            if pos >= input.len() {
                return None;
            }
            
            if input[pos] == b'}' {
                break;
            }
            
            if input[pos] != b',' {
                return None;
            }
            pos += 1;
            skip_whitespace(input, &mut pos);
        }
    }
    
    if pos >= input.len() || input[pos] != b'}' {
        return None;
    }
    pos += 1;
    
    let count = entries.len() as u64;
    let capacity = entries.capacity() as u64;
    let ptr = entries.as_mut_ptr();
    core::mem::forget(entries);
    
    Some((JsonValue {
        kind: JsonKind::Object,
        data: JsonData {
            object_val: ManuallyDrop::new(JsonObject {
                entries: ptr,
                count,
                capacity,
            }),
        },
    }, pos))
}

unsafe fn skip_whitespace(input: &[u8], pos: &mut usize) {
    while *pos < input.len() && matches!(input[*pos], b' ' | b'\t' | b'\n' | b'\r') {
        *pos += 1;
    }
}

unsafe fn free_json_value(value: JsonValue) {
    match value.kind {
        JsonKind::String => {
            let s = value.data.str_val;
            if !s.ptr.is_null() && s.capacity > 0 {
                alloc::alloc::dealloc(s.ptr, alloc::alloc::Layout::array::<u8>(s.capacity as usize).unwrap());
            }
        }
        JsonKind::Array => {
            let arr = value.data.array_val;
            if !arr.items.is_null() && arr.capacity > 0 {
                let items = alloc::vec::Vec::from_raw_parts(arr.items, arr.count as usize, arr.capacity as usize);
                for item in items {
                    free_json_value(item);
                }
            }
        }
        JsonKind::Object => {
            let obj = value.data.object_val;
            if !obj.entries.is_null() && obj.capacity > 0 {
                let entries = alloc::vec::Vec::from_raw_parts(obj.entries, obj.count as usize, obj.capacity as usize);
                for entry in entries {
                    if !entry.key.is_null() && entry.key_len > 0 {
                        alloc::alloc::dealloc(entry.key, alloc::alloc::Layout::array::<u8>(entry.key_len as usize).unwrap());
                    }
                    free_json_value(entry.value);
                }
            }
        }
        _ => {}
    }
}

unsafe fn stringify_json_value(value: &JsonValue, output: &mut [u8]) -> u64 {
    let mut pos = 0;
    
    match value.kind {
        JsonKind::Null => {
            if pos + 4 <= output.len() {
                output[pos..pos + 4].copy_from_slice(b"null");
                pos += 4;
            }
        }
        JsonKind::Bool => {
            if value.data.bool_val {
                if pos + 4 <= output.len() {
                    output[pos..pos + 4].copy_from_slice(b"true");
                    pos += 4;
                }
            } else {
                if pos + 5 <= output.len() {
                    output[pos..pos + 5].copy_from_slice(b"false");
                    pos += 5;
                }
            }
        }
        JsonKind::Number => {
            let num_str = alloc::string::String::new();
            let _ = num_str;
            if pos + 32 <= output.len() {
                let s = format_f64(value.data.num_val, &mut output[pos..pos + 32]);
                pos += s.len();
            }
        }
        JsonKind::String => {
            let s = &value.data.str_val;
            if pos + 1 <= output.len() {
                output[pos] = b'"';
                pos += 1;
            }
            if !s.ptr.is_null() && s.len > 0 {
                let str_slice = core::slice::from_raw_parts(s.ptr, s.len as usize);
                if pos + str_slice.len() <= output.len() {
                    output[pos..pos + str_slice.len()].copy_from_slice(str_slice);
                    pos += str_slice.len();
                }
            }
            if pos + 1 <= output.len() {
                output[pos] = b'"';
                pos += 1;
            }
        }
        JsonKind::Array => {
            let arr = &value.data.array_val;
            if pos + 1 <= output.len() {
                output[pos] = b'[';
                pos += 1;
            }
            if !arr.items.is_null() && arr.count > 0 {
                let items = core::slice::from_raw_parts(arr.items, arr.count as usize);
                for (i, item) in items.iter().enumerate() {
                    if i > 0 && pos + 1 <= output.len() {
                        output[pos] = b',';
                        pos += 1;
                    }
                    pos += stringify_json_value(item, &mut output[pos..]) as usize;
                }
            }
            if pos + 1 <= output.len() {
                output[pos] = b']';
                pos += 1;
            }
        }
        JsonKind::Object => {
            let obj = &value.data.object_val;
            if pos + 1 <= output.len() {
                output[pos] = b'{';
                pos += 1;
            }
            if !obj.entries.is_null() && obj.count > 0 {
                let entries = core::slice::from_raw_parts(obj.entries, obj.count as usize);
                for (i, entry) in entries.iter().enumerate() {
                    if i > 0 && pos + 1 <= output.len() {
                        output[pos] = b',';
                        pos += 1;
                    }
                    if pos + 1 <= output.len() {
                        output[pos] = b'"';
                        pos += 1;
                    }
                    if !entry.key.is_null() && entry.key_len > 0 {
                        let key_slice = core::slice::from_raw_parts(entry.key, entry.key_len as usize);
                        if pos + key_slice.len() <= output.len() {
                            output[pos..pos + key_slice.len()].copy_from_slice(key_slice);
                            pos += key_slice.len();
                        }
                    }
                    if pos + 2 <= output.len() {
                        output[pos] = b'"';
                        output[pos + 1] = b':';
                        pos += 2;
                    }
                    pos += stringify_json_value(&entry.value, &mut output[pos..]) as usize;
                }
            }
            if pos + 1 <= output.len() {
                output[pos] = b'}';
                pos += 1;
            }
        }
    }
    
    pos as u64
}

fn format_f64(num: f64, buf: &mut [u8]) -> &[u8] {
    if num.is_nan() {
        return b"null";
    }
    if num.is_infinite() {
        return b"null";
    }
    
    let mut pos = 0;
    
    if num < 0.0 {
        if pos < buf.len() {
            buf[pos] = b'-';
            pos += 1;
        }
    }
    
    let abs_num = num.abs();
    let int_part = abs_num as u64;
    let frac_part = abs_num - int_part as f64;
    
    if int_part == 0 {
        if pos < buf.len() {
            buf[pos] = b'0';
            pos += 1;
        }
    } else {
        let mut digits = [0u8; 20];
        let mut digit_count = 0;
        let mut n = int_part;
        while n > 0 {
            digits[digit_count] = (n % 10) as u8 + b'0';
            n /= 10;
            digit_count += 1;
        }
        for i in (0..digit_count).rev() {
            if pos < buf.len() {
                buf[pos] = digits[i];
                pos += 1;
            }
        }
    }
    
    if frac_part > 0.0 {
        if pos < buf.len() {
            buf[pos] = b'.';
            pos += 1;
        }
        
        let mut frac = frac_part;
        for _ in 0..15 {
            frac *= 10.0;
            let digit = frac as u8;
            if pos < buf.len() {
                buf[pos] = digit + b'0';
                pos += 1;
            }
            frac -= digit as f64;
            if frac < 1e-10 {
                break;
            }
        }
    }
    
    &buf[..pos]
}

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(feature = "std")]
use std::format;
