mod rt;

use std::io::{self, Write};

#[no_mangle]
pub extern "C" fn wolstn_rt_console_log(data: *const u8, len: u64) {
    if data.is_null() || len == 0 {
        println!();
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts(data, len as usize) };
    let s = String::from_utf8_lossy(slice);
    println!("{}", s);
}

#[no_mangle]
pub extern "C" fn wolstn_rt_console_error(data: *const u8, len: u64) {
    if data.is_null() || len == 0 {
        eprintln!();
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts(data, len as usize) };
    let s = String::from_utf8_lossy(slice);
    eprintln!("{}", s);
}

#[no_mangle]
pub extern "C" fn wolstn_rt_init() {
    let _ = io::stdout().flush();
}
