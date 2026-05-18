use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../metadata/wolstn.meta.json");
    
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("wolstn.meta.json");
    
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let crates_dir = Path::new(&manifest_dir).parent().unwrap();
    let workspace_root = crates_dir.parent().unwrap();
    let src_path = workspace_root.join("metadata/wolstn.meta.json");
    
    fs::copy(&src_path, &dest_path).unwrap();
    println!("cargo:warning=Generated module metadata: {:?}", dest_path);
}
