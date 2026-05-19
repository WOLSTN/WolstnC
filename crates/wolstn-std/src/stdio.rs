#[cfg(feature = "std")]
use std::io::{self, BufRead, Write};

pub struct Stdio;

impl Stdio {
    #[cfg(feature = "std")]
    pub fn read_line() -> Option<String> {
        let stdin = io::stdin();
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(_) => {
                if line.ends_with('\n') {
                    line.pop();
                }
                if line.ends_with('\r') {
                    line.pop();
                }
                Some(line)
            }
            Err(_) => None,
        }
    }

    #[cfg(not(feature = "std"))]
    pub fn read_line() -> Option<String> {
        None
    }

    #[cfg(feature = "std")]
    pub fn read_number() -> Option<f64> {
        let line = Self::read_line()?;
        line.trim().parse().ok()
    }

    #[cfg(not(feature = "std"))]
    pub fn read_number() -> Option<f64> {
        None
    }

    #[cfg(feature = "std")]
    pub fn write(s: &str) -> bool {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        handle.write_all(s.as_bytes()).is_ok()
    }

    #[cfg(not(feature = "std"))]
    pub fn write(_s: &str) -> bool {
        false
    }

    #[cfg(feature = "std")]
    pub fn write_line(s: &str) -> bool {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        handle.write_all(s.as_bytes()).is_ok() && handle.write_all(b"\n").is_ok()
    }

    #[cfg(not(feature = "std"))]
    pub fn write_line(_s: &str) -> bool {
        false
    }
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_stdio_read_line(data: *mut u8, max_len: u64) -> i64 {
    if data.is_null() || max_len == 0 {
        return -1;
    }

    if let Some(line) = Stdio::read_line() {
        let bytes = line.as_bytes();
        let len = bytes.len().min(max_len as usize);
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), data, len);
        }
        len as i64
    } else {
        -1
    }
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_stdio_read_line(_data: *mut u8, _max_len: u64) -> i64 {
    -1
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_stdio_read_number() -> f64 {
    Stdio::read_number().unwrap_or(0.0)
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_stdio_read_number() -> f64 {
    0.0
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_stdio_write(data: *const u8, len: u64) -> i64 {
    if data.is_null() {
        return -1;
    }

    let s = unsafe {
        let slice = core::slice::from_raw_parts(data, len as usize);
        core::str::from_utf8_unchecked(slice)
    };

    if Stdio::write(s) {
        len as i64
    } else {
        -1
    }
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_stdio_write(_data: *const u8, _len: u64) -> i64 {
    -1
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_stdio_write_line(data: *const u8, len: u64) -> i64 {
    if data.is_null() {
        return -1;
    }

    let s = unsafe {
        let slice = core::slice::from_raw_parts(data, len as usize);
        core::str::from_utf8_unchecked(slice)
    };

    if Stdio::write_line(s) {
        (len + 1) as i64
    } else {
        -1
    }
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_stdio_write_line(_data: *const u8, _len: u64) -> i64 {
    -1
}
