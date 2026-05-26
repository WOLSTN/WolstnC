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
        let newline = b"\n";
        wolstn_rt_console_log(newline.as_ptr(), 1);
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_console_log_end() {
    #[cfg(feature = "std")]
    {
        println!();
    }
    #[cfg(not(feature = "std"))]
    unsafe {
        let newline = b"\n";
        wolstn_rt_console_log(newline.as_ptr(), 1);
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

#[no_mangle]
pub extern "C" fn wolstn_std_console_log_num(value: f64) {
    #[cfg(feature = "std")]
    {
        println!("{}", value);
    }
    #[cfg(not(feature = "std"))]
    {
        let mut buf = [0u8; 32];
        let s = format_f64_no_std(value, &mut buf);
        unsafe {
            wolstn_rt_console_log(s.as_ptr(), s.len() as u64);
            let newline = b"\n";
            wolstn_rt_console_log(newline.as_ptr(), 1);
        }
    }
}

#[cfg(not(feature = "std"))]
fn format_f64_no_std(value: f64, buf: &mut [u8; 32]) -> &str {
    let mut i = 0;
    if value < 0.0 {
        buf[i] = b'-';
        i += 1;
    }
    let mut v = value.abs();
    let int_part = v as u64;
    
    if int_part == 0 {
        buf[i] = b'0';
        i += 1;
    } else {
        let mut digits = [0u8; 20];
        let mut d = 0;
        let mut n = int_part;
        while n > 0 {
            digits[d] = (n % 10) as u8 + b'0';
            n /= 10;
            d += 1;
        }
        for j in (0..d).rev() {
            buf[i] = digits[j];
            i += 1;
        }
    }
    
    buf[i] = b'\0';
    core::str::from_utf8_unchecked(&buf[..i])
}
