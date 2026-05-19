#[cfg(feature = "std")]
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Math;

impl Math {
    #[cfg(feature = "std")]
    pub fn random() -> f64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let nanos = now.as_nanos();
        let seed = (nanos & 0xFFFFFFFFFFFFFFFF) as u64;
        
        let mut state = seed;
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let result = state.wrapping_mul(0x2545F4914F6CDD1D);
        
        (result as f64) / (u64::MAX as f64)
    }

    #[cfg(not(feature = "std"))]
    pub fn random() -> f64 {
        0.5
    }

    #[cfg(feature = "std")]
    pub fn random_int(min: i64, max: i64) -> i64 {
        let r = Self::random();
        let range = (max - min + 1) as f64;
        min + (r * range) as i64
    }

    #[cfg(not(feature = "std"))]
    pub fn random_int(_min: i64, _max: i64) -> i64 {
        0
    }

    pub fn floor(x: f64) -> f64 {
        x.floor()
    }

    pub fn ceil(x: f64) -> f64 {
        x.ceil()
    }

    pub fn round(x: f64) -> f64 {
        x.round()
    }

    pub fn abs(x: f64) -> f64 {
        x.abs()
    }

    pub fn min(a: f64, b: f64) -> f64 {
        a.min(b)
    }

    pub fn max(a: f64, b: f64) -> f64 {
        a.max(b)
    }

    pub fn pow(base: f64, exp: f64) -> f64 {
        base.powf(exp)
    }

    pub fn sqrt(x: f64) -> f64 {
        x.sqrt()
    }
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_math_random() -> f64 {
    Math::random()
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_math_random() -> f64 {
    0.5
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_math_random_int(min: i64, max: i64) -> i64 {
    Math::random_int(min, max)
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_math_random_int(_min: i64, _max: i64) -> i64 {
    0
}

#[no_mangle]
pub extern "C" fn wolstn_std_math_floor(x: f64) -> f64 {
    Math::floor(x)
}

#[no_mangle]
pub extern "C" fn wolstn_std_math_ceil(x: f64) -> f64 {
    Math::ceil(x)
}

#[no_mangle]
pub extern "C" fn wolstn_std_math_round(x: f64) -> f64 {
    Math::round(x)
}

#[no_mangle]
pub extern "C" fn wolstn_std_math_abs(x: f64) -> f64 {
    Math::abs(x)
}

#[no_mangle]
pub extern "C" fn wolstn_std_math_min(a: f64, b: f64) -> f64 {
    Math::min(a, b)
}

#[no_mangle]
pub extern "C" fn wolstn_std_math_max(a: f64, b: f64) -> f64 {
    Math::max(a, b)
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_math_pow(base: f64, exp: f64) -> f64 {
    Math::pow(base, exp)
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_math_pow(_base: f64, _exp: f64) -> f64 {
    0.0
}

#[no_mangle]
#[cfg(feature = "std")]
pub extern "C" fn wolstn_std_math_sqrt(x: f64) -> f64 {
    Math::sqrt(x)
}

#[no_mangle]
#[cfg(not(feature = "std"))]
pub extern "C" fn wolstn_std_math_sqrt(_x: f64) -> f64 {
    0.0
}
