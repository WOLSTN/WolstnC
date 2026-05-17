#[cfg(feature = "std")]
use std::string::String;
#[cfg(not(feature = "std"))]
use alloc::string::String;

#[cfg(not(feature = "std"))]
use alloc::string::ToString;

pub struct Path;

impl Path {
    pub fn join(paths: &[&str]) -> String {
        let mut result = String::new();
        for (i, path) in paths.iter().enumerate() {
            if i > 0 && !result.ends_with('/') && !result.ends_with('\\') && !path.starts_with('/') && !path.starts_with('\\') {
                result.push('/');
            }
            result.push_str(path);
        }
        result
    }

    pub fn resolve(paths: &[&str]) -> String {
        #[cfg(feature = "std")]
        {
            use std::path::PathBuf;
            let mut buf = PathBuf::new();
            for path in paths {
                buf.push(path);
            }
            buf.canonicalize()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| Self::join(paths))
        }
        #[cfg(not(feature = "std"))]
        {
            Self::join(paths)
        }
    }

    pub fn dirname(path: &str) -> String {
        let idx = path.rfind(|c| c == '/' || c == '\\');
        match idx {
            Some(0) => "/".to_string(),
            Some(i) => path[..i].to_string(),
            None => ".".to_string(),
        }
    }

    pub fn basename(path: &str) -> String {
        let idx = path.rfind(|c| c == '/' || c == '\\');
        match idx {
            Some(i) => path[i + 1..].to_string(),
            None => path.to_string(),
        }
    }

    pub fn extname(path: &str) -> String {
        let basename = Self::basename(path);
        let idx = basename.rfind('.');
        match idx {
            Some(0) => String::new(),
            Some(i) => basename[i..].to_string(),
            None => String::new(),
        }
    }

    pub fn is_absolute(path: &str) -> bool {
        path.starts_with('/') || (path.len() > 1 && path.as_bytes()[1] == b':')
    }
}

pub fn join(paths: &[&str]) -> String {
    Path::join(paths)
}

pub fn resolve(paths: &[&str]) -> String {
    Path::resolve(paths)
}

pub fn dirname(path: &str) -> String {
    Path::dirname(path)
}

pub fn basename(path: &str) -> String {
    Path::basename(path)
}

pub fn extname(path: &str) -> String {
    Path::extname(path)
}
