#[cfg(feature = "std")]
use std::string::String;
#[cfg(not(feature = "std"))]
use alloc::string::String;

#[cfg(feature = "std")]
use std::vec::Vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

#[cfg(not(feature = "std"))]
use alloc::string::ToString;

pub struct Process;

#[cfg(not(feature = "std"))]
extern "C" {
    fn wolstn_rt_exit(code: i32) -> !;
}

impl Process {
    #[cfg(feature = "std")]
    pub fn exit(code: i32) -> ! {
        std::process::exit(code)
    }

    #[cfg(not(feature = "std"))]
    pub fn exit(code: i32) -> ! {
        unsafe { wolstn_rt_exit(code) }
    }

    #[cfg(feature = "std")]
    pub fn get_env(key: &str) -> Option<String> {
        std::env::var(key).ok()
    }

    #[cfg(not(feature = "std"))]
    pub fn get_env(_key: &str) -> Option<String> {
        None
    }

    #[cfg(feature = "std")]
    pub fn set_env(key: &str, value: &str) {
        std::env::set_var(key, value);
    }

    #[cfg(not(feature = "std"))]
    pub fn set_env(_key: &str, _value: &str) {}

    #[cfg(feature = "std")]
    pub fn cwd() -> String {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| ".".to_string())
    }

    #[cfg(not(feature = "std"))]
    pub fn cwd() -> String {
        ".".to_string()
    }

    #[cfg(feature = "std")]
    pub fn args() -> Vec<String> {
        std::env::args().collect()
    }

    #[cfg(not(feature = "std"))]
    pub fn args() -> Vec<String> {
        Vec::new()
    }

    #[cfg(feature = "std")]
    pub fn pid() -> u32 {
        std::process::id()
    }

    #[cfg(not(feature = "std"))]
    pub fn pid() -> u32 {
        0
    }

    #[cfg(feature = "std")]
    pub fn arch() -> &'static str {
        std::env::consts::ARCH
    }

    #[cfg(not(feature = "std"))]
    pub fn arch() -> &'static str {
        "unknown"
    }

    #[cfg(feature = "std")]
    pub fn platform() -> &'static str {
        std::env::consts::OS
    }

    #[cfg(not(feature = "std"))]
    pub fn platform() -> &'static str {
        "unknown"
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_process_exit(code: i32) -> ! {
    #[cfg(feature = "std")]
    {
        std::process::exit(code)
    }
    #[cfg(not(feature = "std"))]
    unsafe {
        wolstn_rt_exit(code)
    }
}

#[cfg(feature = "std")]
pub fn exit(code: i32) -> ! {
    Process::exit(code)
}

#[cfg(not(feature = "std"))]
pub fn exit(code: i32) -> ! {
    Process::exit(code)
}

#[cfg(feature = "std")]
pub fn get_env(key: &str) -> Option<String> {
    Process::get_env(key)
}

#[cfg(not(feature = "std"))]
pub fn get_env(_key: &str) -> Option<String> {
    None
}

#[cfg(feature = "std")]
pub fn cwd() -> String {
    Process::cwd()
}

#[cfg(not(feature = "std"))]
pub fn cwd() -> String {
    ".".to_string()
}
