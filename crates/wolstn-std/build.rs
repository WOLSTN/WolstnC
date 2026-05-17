use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("wolstn.meta.json");
    
    let mut exports = HashMap::new();
    
    exports.insert("console".to_string(), serde_json::json!({
        "type": "object",
        "members": {
            "log": {
                "type": "function",
                "symbol": "wolstn_std_console_log",
                "params": [
                    { "name": "data", "type": "pointer" },
                    { "name": "len", "type": "u64" }
                ],
                "return_type": "void"
            },
            "error": {
                "type": "function",
                "symbol": "wolstn_std_console_error",
                "params": [
                    { "name": "data", "type": "pointer" },
                    { "name": "len", "type": "u64" }
                ],
                "return_type": "void"
            }
        }
    }));
    
    exports.insert("process".to_string(), serde_json::json!({
        "type": "object",
        "members": {
            "exit": {
                "type": "function",
                "symbol": "wolstn_std_process_exit",
                "params": [
                    { "name": "code", "type": "i32" }
                ],
                "return_type": "void"
            }
        }
    }));
    
    let metadata = serde_json::json!({
        "name": "wolstn",
        "version": env!("CARGO_PKG_VERSION"),
        "exports": exports
    });
    
    fs::write(&dest_path, serde_json::to_string_pretty(&metadata).unwrap()).unwrap();
    println!("cargo:warning=Generated module metadata: {:?}", dest_path);
}
