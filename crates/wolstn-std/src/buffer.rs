#[cfg(feature = "std")]
use std::vec::Vec;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

#[cfg(feature = "std")]
use std::string::String;
#[cfg(not(feature = "std"))]
use alloc::string::String;

#[cfg(not(feature = "std"))]
use alloc::string::ToString;

pub struct Buffer {
    data: Vec<u8>,
}

impl Buffer {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
        }
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self {
            data: bytes.to_vec(),
        }
    }

    pub fn from_string(s: &str) -> Self {
        Self {
            data: s.as_bytes().to_vec(),
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    pub fn as_ptr(&self) -> *const u8 {
        self.data.as_ptr()
    }

    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.data.as_mut_ptr()
    }

    pub fn push(&mut self, byte: u8) {
        self.data.push(byte);
    }

    pub fn extend(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
    }

    pub fn read_u8(&self, offset: usize) -> Option<u8> {
        self.data.get(offset).copied()
    }

    pub fn write_u8(&mut self, offset: usize, value: u8) -> bool {
        if offset < self.data.len() {
            self.data[offset] = value;
            true
        } else {
            false
        }
    }

    pub fn read_u16_le(&self, offset: usize) -> Option<u16> {
        if offset + 2 <= self.data.len() {
            Some(u16::from_le_bytes([self.data[offset], self.data[offset + 1]]))
        } else {
            None
        }
    }

    pub fn write_u16_le(&mut self, offset: usize, value: u16) -> bool {
        if offset + 2 <= self.data.len() {
            let bytes = value.to_le_bytes();
            self.data[offset] = bytes[0];
            self.data[offset + 1] = bytes[1];
            true
        } else {
            false
        }
    }

    pub fn read_u32_le(&self, offset: usize) -> Option<u32> {
        if offset + 4 <= self.data.len() {
            let bytes: [u8; 4] = [
                self.data[offset],
                self.data[offset + 1],
                self.data[offset + 2],
                self.data[offset + 3],
            ];
            Some(u32::from_le_bytes(bytes))
        } else {
            None
        }
    }

    pub fn write_u32_le(&mut self, offset: usize, value: u32) -> bool {
        if offset + 4 <= self.data.len() {
            let bytes = value.to_le_bytes();
            self.data[offset..offset + 4].copy_from_slice(&bytes);
            true
        } else {
            false
        }
    }

    pub fn read_u64_le(&self, offset: usize) -> Option<u64> {
        if offset + 8 <= self.data.len() {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&self.data[offset..offset + 8]);
            Some(u64::from_le_bytes(bytes))
        } else {
            None
        }
    }

    pub fn write_u64_le(&mut self, offset: usize, value: u64) -> bool {
        if offset + 8 <= self.data.len() {
            let bytes = value.to_le_bytes();
            self.data[offset..offset + 8].copy_from_slice(&bytes);
            true
        } else {
            false
        }
    }

    #[cfg(feature = "std")]
    pub fn to_string_lossy(&self) -> String {
        String::from_utf8_lossy(&self.data).to_string()
    }

    #[cfg(not(feature = "std"))]
    pub fn to_string_lossy(&self) -> String {
        core::str::from_utf8(&self.data)
            .map(|s| s.to_string())
            .unwrap_or_else(|_| String::new())
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new()
    }
}

pub fn from(bytes: &[u8]) -> Buffer {
    Buffer::from_bytes(bytes)
}

pub fn alloc(size: usize) -> Buffer {
    Buffer::with_capacity(size)
}
