use core::ptr;

#[repr(C)]
pub struct Promise {
    state: PromiseState,
    result: PromiseResult,
    on_fulfilled: Option<unsafe extern "C" fn(*const PromiseResult)>,
    on_rejected: Option<unsafe extern "C" fn(*const PromiseResult)>,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub enum PromiseState {
    Pending = 0,
    Fulfilled = 1,
    Rejected = 2,
}

#[repr(C)]
pub union PromiseResult {
    value: *const u8,
    error: *const u8,
    none: (),
}

#[repr(C)]
pub struct PromiseHandle {
    ptr: *mut Promise,
}

impl Promise {
    pub fn new() -> Self {
        Self {
            state: PromiseState::Pending,
            result: PromiseResult { none: () },
            on_fulfilled: None,
            on_rejected: None,
        }
    }

    pub fn is_pending(&self) -> bool {
        self.state == PromiseState::Pending
    }

    pub fn is_fulfilled(&self) -> bool {
        self.state == PromiseState::Fulfilled
    }

    pub fn is_rejected(&self) -> bool {
        self.state == PromiseState::Rejected
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_promise_new() -> *mut Promise {
    let promise = Box::new(Promise::new());
    Box::into_raw(promise)
}

#[no_mangle]
pub extern "C" fn wolstn_rt_promise_free(promise: *mut Promise) {
    if !promise.is_null() {
        unsafe {
            drop(Box::from_raw(promise));
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_promise_resolve(promise: *mut Promise, value: *const u8, len: u64) {
    if promise.is_null() {
        return;
    }
    unsafe {
        let p = &mut *promise;
        if p.state == PromiseState::Pending {
            p.state = PromiseState::Fulfilled;
            p.result = PromiseResult { value };
            if let Some(cb) = p.on_fulfilled {
                cb(&p.result);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_promise_reject(promise: *mut Promise, error: *const u8, len: u64) {
    if promise.is_null() {
        return;
    }
    unsafe {
        let p = &mut *promise;
        if p.state == PromiseState::Pending {
            p.state = PromiseState::Rejected;
            p.result = PromiseResult { error };
            if let Some(cb) = p.on_rejected {
                cb(&p.result);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_promise_then(
    promise: *mut Promise,
    on_fulfilled: Option<unsafe extern "C" fn(*const PromiseResult)>,
    on_rejected: Option<unsafe extern "C" fn(*const PromiseResult)>,
) {
    if promise.is_null() {
        return;
    }
    unsafe {
        let p = &mut *promise;
        p.on_fulfilled = on_fulfilled;
        p.on_rejected = on_rejected;

        if p.state == PromiseState::Fulfilled {
            if let Some(cb) = on_fulfilled {
                cb(&p.result);
            }
        } else if p.state == PromiseState::Rejected {
            if let Some(cb) = on_rejected {
                cb(&p.result);
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_promise_await(promise: *mut Promise) -> i32 {
    if promise.is_null() {
        return 0;
    }
    unsafe {
        let p = &*promise;
        if p.state == PromiseState::Fulfilled {
            1
        } else if p.state == PromiseState::Rejected {
            2
        } else {
            0
        }
    }
}

#[no_mangle]
pub extern "C" fn wolstn_rt_promise_state(promise: *const Promise) -> i32 {
    if promise.is_null() {
        return 0;
    }
    unsafe {
        (*promise).state as i32
    }
}
