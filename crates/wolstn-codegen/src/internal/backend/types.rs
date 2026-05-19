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
