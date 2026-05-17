#[cfg(feature = "std")]
use std::fs;
#[cfg(feature = "std")]
use std::path::Path;

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

pub struct Fs;

impl Fs {
    #[cfg(feature = "std")]
    pub fn read_file_sync(path: &str) -> Option<Vec<u8>> {
        fs::read(path).ok()
    }

    #[cfg(not(feature = "std"))]
    pub fn read_file_sync(_path: &str) -> Option<Vec<u8>> {
        None
    }

    #[cfg(feature = "std")]
    pub fn write_file_sync(path: &str, data: &[u8]) -> bool {
        fs::write(path, data).is_ok()
    }

    #[cfg(not(feature = "std"))]
    pub fn write_file_sync(_path: &str, _data: &[u8]) -> bool {
        false
    }

    #[cfg(feature = "std")]
    pub fn exists(path: &str) -> bool {
        Path::new(path).exists()
    }

    #[cfg(not(feature = "std"))]
    pub fn exists(_path: &str) -> bool {
        false
    }

    #[cfg(feature = "std")]
    pub fn mkdir(path: &str) -> bool {
        fs::create_dir_all(path).is_ok()
    }

    #[cfg(not(feature = "std"))]
    pub fn mkdir(_path: &str) -> bool {
        false
    }

    #[cfg(feature = "std")]
    pub fn rm(path: &str) -> bool {
        if Path::new(path).is_dir() {
            fs::remove_dir_all(path).is_ok()
        } else {
            fs::remove_file(path).is_ok()
        }
    }

    #[cfg(not(feature = "std"))]
    pub fn rm(_path: &str) -> bool {
        false
    }
}

#[cfg(feature = "std")]
pub fn read_file_sync(path: &str) -> Option<Vec<u8>> {
    Fs::read_file_sync(path)
}

#[cfg(not(feature = "std"))]
pub fn read_file_sync(_path: &str) -> Option<Vec<u8>> {
    None
}

#[cfg(feature = "std")]
pub fn write_file_sync(path: &str, data: &[u8]) -> bool {
    Fs::write_file_sync(path, data)
}

#[cfg(not(feature = "std"))]
pub fn write_file_sync(_path: &str, _data: &[u8]) -> bool {
    false
}
