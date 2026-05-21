use core::ptr;
use crate::rt::gc;

#[repr(C)]
pub struct Regex {
    pattern: *const u8,
    pattern_len: u64,
    flags: u32,
}

#[repr(C)]
pub struct RegexMatch {
    start: u64,
    end: u64,
    matched: bool,
}

#[repr(C)]
pub struct RegexMatches {
    matches: *mut RegexMatch,
    count: u64,
    capacity: u64,
}

pub const REGEX_FLAG_GLOBAL: u32 = 1;
pub const REGEX_FLAG_IGNORE_CASE: u32 = 2;
pub const REGEX_FLAG_MULTILINE: u32 = 4;
pub const REGEX_FLAG_DOTALL: u32 = 8;
pub const REGEX_FLAG_UNICODE: u32 = 16;
pub const REGEX_FLAG_STICKY: u32 = 32;

#[no_mangle]
pub extern "C" fn wolstn_rt_regex_new(pattern: *const u8, pattern_len: u64, flags: u32) -> *mut Regex {
    if pattern.is_null() || pattern_len == 0 {
        return ptr::null_mut();
    }
    let regex = Box::new(Regex {
        pattern,
        pattern_len,
        flags,
    });
    Box::into_raw(regex)
}

#[no_mangle]
pub extern "C" fn wolstn_rt_regex_free(regex: *mut Regex) {
    if !regex.is_null() {
        unsafe {
            drop(Box::from_raw(regex));
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_regex_test(regex: *const Regex, input: *const u8, input_len: u64) -> bool {
    if regex.is_null() || input.is_null() || input_len == 0 {
        return false;
    }
    unsafe {
        let r = &*regex;
        let pattern = core::slice::from_raw_parts(r.pattern, r.pattern_len as usize);
        let text = core::slice::from_raw_parts(input, input_len as usize);
        
        simple_regex_match(pattern, text).is_some()
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_regex_exec(regex: *const Regex, input: *const u8, input_len: u64) -> RegexMatch {
    if regex.is_null() || input.is_null() || input_len == 0 {
        return RegexMatch {
            start: 0,
            end: 0,
            matched: false,
        };
    }
    unsafe {
        let r = &*regex;
        let pattern = core::slice::from_raw_parts(r.pattern, r.pattern_len as usize);
        let text = core::slice::from_raw_parts(input, input_len as usize);
        
        match simple_regex_match(pattern, text) {
            Some((start, end)) => RegexMatch {
                start: start as u64,
                end: end as u64,
                matched: true,
            },
            None => RegexMatch {
                start: 0,
                end: 0,
                matched: false,
            },
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_regex_match_all(regex: *const Regex, input: *const u8, input_len: u64) -> RegexMatches {
    if regex.is_null() || input.is_null() || input_len == 0 {
        return RegexMatches {
            matches: ptr::null_mut(),
            count: 0,
            capacity: 0,
        };
    }
    
    unsafe {
        let r = &*regex;
        let pattern = core::slice::from_raw_parts(r.pattern, r.pattern_len as usize);
        let text = core::slice::from_raw_parts(input, input_len as usize);
        
        let mut matches_vec: std::vec::Vec<RegexMatch> = std::vec::Vec::new();
        let mut pos = 0;
        
        while pos < text.len() {
            if let Some((start, end)) = simple_regex_match_at(pattern, text, pos) {
                matches_vec.push(RegexMatch {
                    start: start as u64,
                    end: end as u64,
                    matched: true,
                });
                pos = if end > pos { end } else { pos + 1 };
            } else {
                pos += 1;
            }
        }
        
        let count = matches_vec.len() as u64;
        let capacity = matches_vec.capacity() as u64;
        let ptr = matches_vec.as_mut_ptr();
        core::mem::forget(matches_vec);
        
        RegexMatches {
            matches: ptr,
            count,
            capacity,
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_regex_matches_free(matches: *mut RegexMatches) {
    if matches.is_null() {
        return;
    }
    unsafe {
        let m = &mut *matches;
        if !m.matches.is_null() && m.capacity > 0 {
            let _ = std::vec::Vec::from_raw_parts(m.matches, m.count as usize, m.capacity as usize);
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_regex_replace(
    regex: *const Regex,
    input: *const u8,
    input_len: u64,
    replacement: *const u8,
    replacement_len: u64,
    output: *mut u8,
    output_capacity: u64,
) -> u64 {
    if regex.is_null() || input.is_null() || replacement.is_null() || output.is_null() {
        return 0;
    }
    
    unsafe {
        let r = &*regex;
        let pattern = core::slice::from_raw_parts(r.pattern, r.pattern_len as usize);
        let text = core::slice::from_raw_parts(input, input_len as usize);
        let repl = core::slice::from_raw_parts(replacement, replacement_len as usize);
        let out = core::slice::from_raw_parts_mut(output, output_capacity as usize);
        
        let mut result_len = 0;
        let mut pos = 0;
        let mut last_end = 0;
        
        while pos < text.len() {
            if let Some((start, end)) = simple_regex_match_at(pattern, text, pos) {
                if result_len + (start - last_end) + repl.len() <= out.len() {
                    out[result_len..result_len + (start - last_end)].copy_from_slice(&text[last_end..start]);
                    result_len += start - last_end;
                    out[result_len..result_len + repl.len()].copy_from_slice(repl);
                    result_len += repl.len();
                    last_end = end;
                    pos = if end > pos { end } else { pos + 1 };
                } else {
                    break;
                }
            } else {
                pos += 1;
            }
        }
        
        if last_end < text.len() && result_len + (text.len() - last_end) <= out.len() {
            out[result_len..result_len + (text.len() - last_end)].copy_from_slice(&text[last_end..]);
            result_len += text.len() - last_end;
        }
        
        result_len as u64
    }
}

fn simple_regex_match(pattern: &[u8], text: &[u8]) -> Option<(usize, usize)> {
    if pattern.is_empty() {
        return Some((0, 0));
    }
    
    for i in 0..=text.len().saturating_sub(pattern.len()) {
        if text[i..].starts_with(pattern) {
            return Some((i, i + pattern.len()));
        }
    }
    None
}

fn simple_regex_match_at(pattern: &[u8], text: &[u8], start: usize) -> Option<(usize, usize)> {
    if pattern.is_empty() {
        return Some((start, start));
    }
    
    if start + pattern.len() <= text.len() && text[start..].starts_with(pattern) {
        Some((start, start + pattern.len()))
    } else {
        None
    }
}

#[cfg(not(feature = "std"))]
extern crate alloc;
