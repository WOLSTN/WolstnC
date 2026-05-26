use crate::rt::gc;
use std::io::{self, Write};

#[no_mangle]
pub unsafe extern "C" fn wolstn_rt_alloc(size: u64) -> *mut u8 {
    gc::alloc(size as usize)
}

#[no_mangle]
pub unsafe extern "C" fn wolstn_rt_free(ptr: *mut u8) {
    gc::free(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn wolstn_rt_gc_add_root(ptr: *mut u8) {
    gc::add_root(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn wolstn_rt_gc_remove_root(ptr: *mut u8) {
    gc::remove_root(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn wolstn_rt_gc_collect() {
    gc::collect()
}

#[no_mangle]
pub extern "C" fn wolstn_rt_init() {
    gc::init();
    let _ = io::stdout().flush();
}
