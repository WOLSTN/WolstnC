#![no_std]
#![no_main]

use core::ffi::c_void;

#[cfg(target_os = "windows")]
mod windows {
    use core::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(nStdHandle: u32) -> *mut c_void;
        fn WriteFile(hFile: *mut c_void, lpBuffer: *const u8, nNumberOfBytesToWrite: u32, lpNumberOfBytesWritten: *mut u32, lpOverlapped: *mut c_void) -> i32;
        fn HeapAlloc(hHeap: *mut c_void, dwFlags: u32, dwBytes: usize) -> *mut c_void;
        fn HeapFree(hHeap: *mut c_void, dwFlags: u32, lpMem: *mut c_void) -> i32;
        fn GetProcessHeap() -> *mut c_void;
        fn ExitProcess(exitCode: u32);
    }

    const STD_OUTPUT_HANDLE: u32 = 0xFFFFFFF5;
    const STD_ERROR_HANDLE: u32 = 0xFFFFFFF6;

    pub fn console_log(data: *const u8, len: u64) {
        unsafe {
            let handle = GetStdHandle(STD_OUTPUT_HANDLE);
            WriteFile(handle, data, len as u32, core::ptr::null_mut(), core::ptr::null_mut());
            WriteFile(handle, b"\n".as_ptr(), 1, core::ptr::null_mut(), core::ptr::null_mut());
        }
    }

    pub fn console_error(data: *const u8, len: u64) {
        unsafe {
            let handle = GetStdHandle(STD_ERROR_HANDLE);
            WriteFile(handle, data, len as u32, core::ptr::null_mut(), core::ptr::null_mut());
            WriteFile(handle, b"\n".as_ptr(), 1, core::ptr::null_mut(), core::ptr::null_mut());
        }
    }

    pub fn alloc(size: usize) -> *mut u8 {
        unsafe {
            let heap = GetProcessHeap();
            HeapAlloc(heap, 0, size) as *mut u8
        }
    }

    pub fn free(ptr: *mut u8) {
        unsafe {
            let heap = GetProcessHeap();
            HeapFree(heap, 0, ptr as *mut c_void);
        }
    }

    pub fn exit(code: i32) -> ! {
        unsafe {
            ExitProcess(code as u32);
        }
        loop {}
    }
}

#[cfg(not(target_os = "windows"))]
mod unix {
    use core::ffi::c_void;

    #[link(name = "c")]
    extern "C" {
        fn write(fd: i32, buf: *const c_void, count: usize) -> isize;
        fn malloc(size: usize) -> *mut c_void;
        fn free(ptr: *mut c_void);
        fn exit(code: i32) -> !;
    }

    const STDOUT: i32 = 1;
    const STDERR: i32 = 2;

    pub fn console_log(data: *const u8, len: u64) {
        unsafe {
            write(STDOUT, data as *const c_void, len as usize);
            write(STDOUT, b"\n".as_ptr() as *const c_void, 1);
        }
    }

    pub fn console_error(data: *const u8, len: u64) {
        unsafe {
            write(STDERR, data as *const c_void, len as usize);
            write(STDERR, b"\n".as_ptr() as *const c_void, 1);
        }
    }

    pub fn alloc(size: usize) -> *mut u8 {
        unsafe { malloc(size) as *mut u8 }
    }

    pub fn free(ptr: *mut u8) {
        unsafe { free(ptr as *mut c_void) }
    }

    pub fn exit(code: i32) -> ! {
        unsafe { exit(code) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_console_log(data: *const u8, len: u64) {
    #[cfg(target_os = "windows")]
    windows::console_log(data, len);
    
    #[cfg(not(target_os = "windows"))]
    unix::console_log(data, len);
}

#[no_mangle]
pub extern "C" fn wolstn_rt_console_error(data: *const u8, len: u64) {
    #[cfg(target_os = "windows")]
    windows::console_error(data, len);
    
    #[cfg(not(target_os = "windows"))]
    unix::console_error(data, len);
}

#[no_mangle]
pub extern "C" fn wolstn_rt_alloc(size: u64) -> *mut u8 {
    #[cfg(target_os = "windows")]
    return windows::alloc(size as usize);
    
    #[cfg(not(target_os = "windows"))]
    return unix::alloc(size as usize);
}

#[no_mangle]
pub extern "C" fn wolstn_rt_free(ptr: *mut u8) {
    #[cfg(target_os = "windows")]
    windows::free(ptr);
    
    #[cfg(not(target_os = "windows"))]
    unix::free(ptr);
}

#[no_mangle]
pub extern "C" fn wolstn_rt_exit(code: i32) -> ! {
    #[cfg(target_os = "windows")]
    windows::exit(code);
    
    #[cfg(not(target_os = "windows"))]
    unix::exit(code);
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    loop {}
}
