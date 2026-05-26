use cranelift::prelude::*;
use cranelift::codegen::isa::CallConv;

pub fn map_type(ir_type: &str) -> Option<Type> {
    match ir_type {
        "i32" | "number" | "literal" => Some(types::F64),
        "i64" => Some(types::I64),
        "f32" => Some(types::F32),
        "f64" => Some(types::F64),
        "bool" | "boolean" => Some(types::I8),
        "string" => Some(types::I64),
        "void" | "undefined" | "null" | "" => None,
        _ => Some(types::F64),
    }
}

pub fn create_signature(
    params: &[String],
    ret: Option<&str>,
) -> Signature {
    let mut sig = Signature::new(CallConv::SystemV);
    
    for param in params {
        if let Some(ty) = map_type(param) {
            sig.params.push(AbiParam::new(ty));
        }
    }
    
    if let Some(ret_type) = ret {
        if let Some(ty) = map_type(ret_type) {
            sig.returns.push(AbiParam::new(ty));
        }
    }
    
    sig
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift::prelude::types;

    mod map_type_tests {
        use super::*;

        #[test]
        fn test_map_type_number() {
            assert_eq!(map_type("number"), Some(types::F64));
        }

        #[test]
        fn test_map_type_literal() {
            assert_eq!(map_type("literal"), Some(types::F64));
        }

        #[test]
        fn test_map_type_i32() {
            assert_eq!(map_type("i32"), Some(types::F64));
        }

        #[test]
        fn test_map_type_i64() {
            assert_eq!(map_type("i64"), Some(types::I64));
        }

        #[test]
        fn test_map_type_f32() {
            assert_eq!(map_type("f32"), Some(types::F32));
        }

        #[test]
        fn test_map_type_f64() {
            assert_eq!(map_type("f64"), Some(types::F64));
        }

        #[test]
        fn test_map_type_bool() {
            assert_eq!(map_type("bool"), Some(types::I8));
        }

        #[test]
        fn test_map_type_boolean() {
            assert_eq!(map_type("boolean"), Some(types::I8));
        }

        #[test]
        fn test_map_type_string() {
            assert_eq!(map_type("string"), Some(types::I64));
        }

        #[test]
        fn test_map_type_void() {
            assert_eq!(map_type("void"), None);
        }

        #[test]
        fn test_map_type_undefined() {
            assert_eq!(map_type("undefined"), None);
        }

        #[test]
        fn test_map_type_null() {
            assert_eq!(map_type("null"), None);
        }

        #[test]
        fn test_map_type_empty_string() {
            assert_eq!(map_type(""), None);
        }

        #[test]
        fn test_map_type_unknown() {
            assert_eq!(map_type("unknown"), Some(types::F64));
        }

        #[test]
        fn test_map_type_object() {
            assert_eq!(map_type("object"), Some(types::F64));
        }

        #[test]
        fn test_map_type_array() {
            assert_eq!(map_type("array"), Some(types::F64));
        }

        #[test]
        fn test_map_type_case_sensitive() {
            assert_eq!(map_type("Number"), Some(types::F64));
            assert_eq!(map_type("NUMBER"), Some(types::F64));
        }
    }

    mod create_signature_tests {
        use super::*;

        #[test]
        fn test_create_signature_no_params_no_return() {
            let sig = create_signature(&[], None);
            assert!(sig.params.is_empty());
            assert!(sig.returns.is_empty());
        }

        #[test]
        fn test_create_signature_with_params() {
            let params = vec!["number".to_string(), "string".to_string()];
            let sig = create_signature(&params, None);
            assert_eq!(sig.params.len(), 2);
            assert!(sig.returns.is_empty());
        }

        #[test]
        fn test_create_signature_with_return() {
            let sig = create_signature(&[], Some("number"));
            assert!(sig.params.is_empty());
            assert_eq!(sig.returns.len(), 1);
        }

        #[test]
        fn test_create_signature_with_params_and_return() {
            let params = vec!["i64".to_string(), "f32".to_string()];
            let sig = create_signature(&params, Some("bool"));
            assert_eq!(sig.params.len(), 2);
            assert_eq!(sig.returns.len(), 1);
        }

        #[test]
        fn test_create_signature_void_return() {
            let sig = create_signature(&[], Some("void"));
            assert!(sig.returns.is_empty());
        }

        #[test]
        fn test_create_signature_void_param() {
            let params = vec!["void".to_string()];
            let sig = create_signature(&params, None);
            assert!(sig.params.is_empty());
        }

        #[test]
        fn test_create_signature_mixed_types() {
            let params = vec![
                "i32".to_string(),
                "i64".to_string(),
                "f32".to_string(),
                "f64".to_string(),
                "bool".to_string(),
                "string".to_string(),
            ];
            let sig = create_signature(&params, Some("void"));
            assert_eq!(sig.params.len(), 6);
            assert!(sig.returns.is_empty());
        }

        #[test]
        fn test_create_signature_unknown_type() {
            let params = vec!["unknown_type".to_string()];
            let sig = create_signature(&params, Some("unknown_type"));
            assert_eq!(sig.params.len(), 1);
            assert_eq!(sig.returns.len(), 1);
        }
    }
}
