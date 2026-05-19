#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(not(feature = "std"))]
use alloc::string::String;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

#[derive(Clone)]
pub struct Array<T> {
    data: Vec<T>,
}

impl<T> Array<T> {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
        }
    }

    pub fn from_vec(vec: Vec<T>) -> Self {
        Self { data: vec }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn push(&mut self, value: T) {
        self.data.push(value);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.data.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.data.get_mut(index)
    }

    pub fn set(&mut self, index: usize, value: T) -> bool {
        if index < self.data.len() {
            self.data[index] = value;
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, index: usize) -> Option<T> {
        if index < self.data.len() {
            Some(self.data.remove(index))
        } else {
            None
        }
    }

    pub fn insert(&mut self, index: usize, value: T) {
        if index <= self.data.len() {
            self.data.insert(index, value);
        }
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.data
    }

    pub fn into_vec(self) -> Vec<T> {
        self.data
    }
}

impl<T: Clone> Array<T> {
    pub fn slice(&self, start: usize, end: usize) -> Array<T> {
        let start = start.min(self.data.len());
        let end = end.min(self.data.len());
        Array::from_vec(self.data[start..end].to_vec())
    }

    pub fn concat(&self, other: &Array<T>) -> Array<T> {
        let mut result = Vec::with_capacity(self.data.len() + other.data.len());
        result.extend(self.data.iter().cloned());
        result.extend(other.data.iter().cloned());
        Array::from_vec(result)
    }

    pub fn fill(&mut self, value: T, start: usize, end: usize) {
        let start = start.min(self.data.len());
        let end = end.min(self.data.len());
        for i in start..end {
            self.data[i] = value.clone();
        }
    }

    pub fn copy_within(&mut self, target: usize, start: usize, end: usize) -> bool {
        let target = target.min(self.data.len());
        let start = start.min(self.data.len());
        let end = end.min(self.data.len());
        
        if target >= self.data.len() || start >= end {
            return false;
        }
        
        let slice = self.data[start..end].to_vec();
        let copy_len = slice.len().min(self.data.len() - target);
        self.data[target..target + copy_len].clone_from_slice(&slice[..copy_len]);
        true
    }
}

impl<T: Clone + PartialEq> Array<T> {
    pub fn index_of(&self, value: &T, from_index: usize) -> isize {
        let start = from_index.min(self.data.len());
        for i in start..self.data.len() {
            if &self.data[i] == value {
                return i as isize;
            }
        }
        -1
    }

    pub fn last_index_of(&self, value: &T, from_index: usize) -> isize {
        let end = from_index.min(self.data.len() - 1);
        for i in (0..=end).rev() {
            if &self.data[i] == value {
                return i as isize;
            }
        }
        -1
    }

    pub fn includes(&self, value: &T, from_index: usize) -> bool {
        self.index_of(value, from_index) >= 0
    }
}

impl<T: Clone> Array<T> {
    pub fn reverse(&mut self) {
        self.data.reverse();
    }

    pub fn shift(&mut self) -> Option<T> {
        if self.data.is_empty() {
            None
        } else {
            Some(self.data.remove(0))
        }
    }

    pub fn unshift(&mut self, value: T) {
        self.data.insert(0, value);
    }

    pub fn splice(&mut self, start: usize, delete_count: usize, items: &[T]) -> Array<T> {
        let start = start.min(self.data.len());
        let delete_count = delete_count.min(self.data.len() - start);
        
        let mut removed = Vec::with_capacity(delete_count);
        for _ in 0..delete_count {
            removed.push(self.data.remove(start));
        }
        
        for (i, item) in items.iter().enumerate() {
            self.data.insert(start + i, item.clone());
        }
        
        Array::from_vec(removed)
    }

    pub fn flat(&self, depth: usize) -> Array<T> 
    where 
        T: core::fmt::Debug
    {
        let mut result = Vec::new();
        self.flat_into(&mut result, depth);
        Array::from_vec(result)
    }
}

impl<T: Clone> Array<T> {
    fn flat_into(&self, result: &mut Vec<T>, _depth: usize) {
        for item in &self.data {
            result.push(item.clone());
        }
    }
}

impl<T: Clone> Array<T> {
    pub fn to_reversed(&self) -> Array<T> {
        let mut reversed = self.data.clone();
        reversed.reverse();
        Array::from_vec(reversed)
    }

    pub fn to_spliced(&self, start: usize, delete_count: usize, items: &[T]) -> Array<T> {
        let mut copy = self.clone();
        copy.splice(start, delete_count, items);
        copy
    }

    pub fn with(&self, index: usize, value: T) -> Option<Array<T>> {
        if index >= self.data.len() {
            return None;
        }
        let mut copy = self.data.clone();
        copy[index] = value;
        Some(Array::from_vec(copy))
    }
}

impl<T> Array<T> {
    pub fn iter(&self) -> core::slice::Iter<'_, T> {
        self.data.iter()
    }

    pub fn iter_mut(&mut self) -> core::slice::IterMut<'_, T> {
        self.data.iter_mut()
    }
}

impl<T> Default for Array<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> core::ops::Index<usize> for Array<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl<T> core::ops::IndexMut<usize> for Array<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_new() -> *mut Array<u8> {
    Box::into_raw(Box::new(Array::new()))
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_free(arr: *mut Array<u8>) {
    if !arr.is_null() {
        unsafe {
            drop(Box::from_raw(arr));
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_len(arr: *const Array<u8>) -> usize {
    if arr.is_null() {
        0
    } else {
        unsafe { (*arr).len() }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_push(arr: *mut Array<u8>, value: u8) {
    if !arr.is_null() {
        unsafe { (*arr).push(value); }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_pop(arr: *mut Array<u8>) -> u8 {
    if arr.is_null() {
        0
    } else {
        unsafe { (*arr).pop().unwrap_or(0) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_get(arr: *const Array<u8>, index: usize) -> u8 {
    if arr.is_null() {
        0
    } else {
        unsafe { (*arr).get(index).copied().unwrap_or(0) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_set(arr: *mut Array<u8>, index: usize, value: u8) -> bool {
    if arr.is_null() {
        false
    } else {
        unsafe { (*arr).set(index, value) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_remove(arr: *mut Array<u8>, index: usize) -> u8 {
    if arr.is_null() {
        0
    } else {
        unsafe { (*arr).remove(index).unwrap_or(0) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_insert(arr: *mut Array<u8>, index: usize, value: u8) {
    if !arr.is_null() {
        unsafe { (*arr).insert(index, value); }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_clear(arr: *mut Array<u8>) {
    if !arr.is_null() {
        unsafe { (*arr).clear(); }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_index_of(arr: *const Array<u8>, value: u8, from_index: usize) -> isize {
    if arr.is_null() {
        -1
    } else {
        unsafe { (*arr).index_of(&value, from_index) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_includes(arr: *const Array<u8>, value: u8, from_index: usize) -> bool {
    if arr.is_null() {
        false
    } else {
        unsafe { (*arr).includes(&value, from_index) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_reverse(arr: *mut Array<u8>) {
    if !arr.is_null() {
        unsafe { (*arr).reverse(); }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_shift(arr: *mut Array<u8>) -> u8 {
    if arr.is_null() {
        0
    } else {
        unsafe { (*arr).shift().unwrap_or(0) }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_std_array_unshift(arr: *mut Array<u8>, value: u8) {
    if !arr.is_null() {
        unsafe { (*arr).unshift(value); }
    }
}
