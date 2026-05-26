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

#[cfg(test)]
mod tests {
    use super::*;

    mod floor_tests {
        use super::*;

        #[test]
        fn test_floor_positive() {
            assert_eq!(Math::floor(3.7), 3.0);
            assert_eq!(Math::floor(5.1), 5.0);
            assert_eq!(Math::floor(0.9), 0.0);
        }

        #[test]
        fn test_floor_negative() {
            assert_eq!(Math::floor(-3.7), -4.0);
            assert_eq!(Math::floor(-5.1), -6.0);
            assert_eq!(Math::floor(-0.1), -1.0);
        }

        #[test]
        fn test_floor_integer() {
            assert_eq!(Math::floor(5.0), 5.0);
            assert_eq!(Math::floor(-5.0), -5.0);
            assert_eq!(Math::floor(0.0), 0.0);
        }

        #[test]
        fn test_floor_special() {
            assert!(Math::floor(f64::NAN).is_nan());
            assert_eq!(Math::floor(f64::INFINITY), f64::INFINITY);
            assert_eq!(Math::floor(f64::NEG_INFINITY), f64::NEG_INFINITY);
        }
    }

    mod ceil_tests {
        use super::*;

        #[test]
        fn test_ceil_positive() {
            assert_eq!(Math::ceil(3.2), 4.0);
            assert_eq!(Math::ceil(5.9), 6.0);
            assert_eq!(Math::ceil(0.1), 1.0);
        }

        #[test]
        fn test_ceil_negative() {
            assert_eq!(Math::ceil(-3.2), -3.0);
            assert_eq!(Math::ceil(-5.9), -5.0);
            assert_eq!(Math::ceil(-0.9), 0.0);
        }

        #[test]
        fn test_ceil_integer() {
            assert_eq!(Math::ceil(5.0), 5.0);
            assert_eq!(Math::ceil(-5.0), -5.0);
            assert_eq!(Math::ceil(0.0), 0.0);
        }
    }

    mod round_tests {
        use super::*;

        #[test]
        fn test_round_positive() {
            assert_eq!(Math::round(3.4), 3.0);
            assert_eq!(Math::round(3.5), 4.0);
            assert_eq!(Math::round(3.6), 4.0);
        }

        #[test]
        fn test_round_negative() {
            assert_eq!(Math::round(-3.4), -3.0);
            assert_eq!(Math::round(-3.5), -4.0);
            assert_eq!(Math::round(-3.6), -4.0);
        }

        #[test]
        fn test_round_half() {
            assert_eq!(Math::round(0.5), 1.0);
            assert_eq!(Math::round(1.5), 2.0);
            assert_eq!(Math::round(2.5), 3.0);
        }
    }

    mod abs_tests {
        use super::*;

        #[test]
        fn test_abs_positive() {
            assert_eq!(Math::abs(5.0), 5.0);
            assert_eq!(Math::abs(0.5), 0.5);
        }

        #[test]
        fn test_abs_negative() {
            assert_eq!(Math::abs(-5.0), 5.0);
            assert_eq!(Math::abs(-0.5), 0.5);
        }

        #[test]
        fn test_abs_zero() {
            assert_eq!(Math::abs(0.0), 0.0);
            assert_eq!(Math::abs(-0.0), 0.0);
        }
    }

    mod min_tests {
        use super::*;

        #[test]
        fn test_min_basic() {
            assert_eq!(Math::min(3.0, 5.0), 3.0);
            assert_eq!(Math::min(5.0, 3.0), 3.0);
        }

        #[test]
        fn test_min_equal() {
            assert_eq!(Math::min(5.0, 5.0), 5.0);
        }

        #[test]
        fn test_min_negative() {
            assert_eq!(Math::min(-3.0, -5.0), -5.0);
            assert_eq!(Math::min(-3.0, 5.0), -3.0);
        }
    }

    mod max_tests {
        use super::*;

        #[test]
        fn test_max_basic() {
            assert_eq!(Math::max(3.0, 5.0), 5.0);
            assert_eq!(Math::max(5.0, 3.0), 5.0);
        }

        #[test]
        fn test_max_equal() {
            assert_eq!(Math::max(5.0, 5.0), 5.0);
        }

        #[test]
        fn test_max_negative() {
            assert_eq!(Math::max(-3.0, -5.0), -3.0);
            assert_eq!(Math::max(-3.0, 5.0), 5.0);
        }
    }

    mod pow_tests {
        use super::*;

        #[test]
        fn test_pow_basic() {
            assert_eq!(Math::pow(2.0, 3.0), 8.0);
            assert_eq!(Math::pow(3.0, 2.0), 9.0);
        }

        #[test]
        fn test_pow_zero_exponent() {
            assert_eq!(Math::pow(5.0, 0.0), 1.0);
            assert_eq!(Math::pow(0.0, 0.0), 1.0);
        }

        #[test]
        fn test_pow_negative_exponent() {
            assert_eq!(Math::pow(2.0, -1.0), 0.5);
            assert_eq!(Math::pow(4.0, -0.5), 0.5);
        }

        #[test]
        fn test_pow_fractional() {
            let result = Math::pow(4.0, 0.5);
            assert!((result - 2.0).abs() < f64::EPSILON);
        }
    }

    mod sqrt_tests {
        use super::*;

        #[test]
        fn test_sqrt_basic() {
            assert_eq!(Math::sqrt(4.0), 2.0);
            assert_eq!(Math::sqrt(9.0), 3.0);
            assert_eq!(Math::sqrt(16.0), 4.0);
        }

        #[test]
        fn test_sqrt_zero() {
            assert_eq!(Math::sqrt(0.0), 0.0);
        }

        #[test]
        fn test_sqrt_one() {
            assert_eq!(Math::sqrt(1.0), 1.0);
        }

        #[test]
        fn test_sqrt_fraction() {
            let result = Math::sqrt(0.25);
            assert!((result - 0.5).abs() < f64::EPSILON);
        }

        #[test]
        fn test_sqrt_negative() {
            assert!(Math::sqrt(-1.0).is_nan());
        }
    }

    #[cfg(feature = "std")]
    mod random_tests {
        use super::*;

        #[test]
        fn test_random_range() {
            for _ in 0..100 {
                let r = Math::random();
                assert!(r >= 0.0);
                assert!(r < 1.0);
            }
        }

        #[test]
        fn test_random_different() {
            let r1 = Math::random();
            let r2 = Math::random();
            assert_ne!(r1, r2);
        }

        #[test]
        fn test_random_int_range() {
            for _ in 0..100 {
                let r = Math::random_int(1, 10);
                assert!(r >= 1);
                assert!(r <= 10);
            }
        }

        #[test]
        fn test_random_int_same_min_max() {
            let r = Math::random_int(5, 5);
            assert_eq!(r, 5);
        }
    }
}
