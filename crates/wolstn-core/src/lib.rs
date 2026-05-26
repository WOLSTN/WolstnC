pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version() -> &'static str {
    VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_not_empty() {
        assert!(!version().is_empty());
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn test_version_format() {
        let v = version();
        assert!(v.contains('.'), "Version should contain a dot");
    }

    #[test]
    fn test_version_static_eq_fn() {
        assert_eq!(VERSION, version());
    }
}
