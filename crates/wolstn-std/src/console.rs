#[cfg(not(feature = "std"))]
extern "C" {
    fn wolstn_rt_console_log(data: *const u8, len: u64);
    fn wolstn_rt_console_error(data: *const u8, len: u64);
}

pub struct Console;

impl Console {
    #[cfg(feature = "std")]
    pub fn log(args: &[&str]) {
        for arg in args {
            print!("{}", arg);
        }
        println!();
    }

    #[cfg(not(feature = "std"))]
    pub fn log(args: &[&str]) {
        for arg in args {
            unsafe {
                wolstn_rt_console_log(arg.as_ptr(), arg.len() as u64);
            }
        }
    }

    #[cfg(feature = "std")]
    pub fn error(args: &[&str]) {
        for arg in args {
            eprint!("{}", arg);
        }
        eprintln!();
    }

    #[cfg(not(feature = "std"))]
    pub fn error(args: &[&str]) {
        for arg in args {
            unsafe {
                wolstn_rt_console_error(arg.as_ptr(), arg.len() as u64);
            }
        }
    }

    #[cfg(feature = "std")]
    pub fn warn(args: &[&str]) {
        eprint!("\x1b[33mwarning\x1b[0m: ");
        for arg in args {
            eprint!("{}", arg);
        }
        eprintln!();
    }

    #[cfg(not(feature = "std"))]
    pub fn warn(args: &[&str]) {
        for arg in args {
            unsafe {
                wolstn_rt_console_error(arg.as_ptr(), arg.len() as u64);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_console_log(data: *const u8, len: u64) {
    #[cfg(feature = "std")]
    {
        let s = unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(data, len as usize)) };
        println!("{}", s);
    }
    #[cfg(not(feature = "std"))]
    unsafe {
        wolstn_rt_console_log(data, len);
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_console_error(data: *const u8, len: u64) {
    #[cfg(feature = "std")]
    {
        let s = unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(data, len as usize)) };
        eprintln!("{}", s);
    }
    #[cfg(not(feature = "std"))]
    unsafe {
        wolstn_rt_console_error(data, len);
    }
}
