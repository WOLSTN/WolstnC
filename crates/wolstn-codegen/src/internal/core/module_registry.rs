use std::collections::HashMap;
use std::path::{Path, PathBuf};
use wolstn_module::ModuleMetadata;
use anyhow::Result;

pub struct ModuleRegistry {
    modules: HashMap<String, ModuleMetadata>,
    search_paths: Vec<PathBuf>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            search_paths: vec![],
        }
    }

    pub fn add_search_path(&mut self, path: PathBuf) {
        self.search_paths.push(path);
    }

    pub fn load_module(&mut self, name: &str) -> Result<&ModuleMetadata> {
        if self.modules.contains_key(name) {
            return Ok(self.modules.get(name).unwrap());
        }

        tracing::info!("load_module: searching for module '{}' in {} paths", name, self.search_paths.len());
        for search_path in &self.search_paths {
            let meta_path = search_path.join(format!("{}.meta.json", name));
            tracing::info!("load_module: checking {:?}", meta_path);
            if meta_path.exists() {
                let metadata = ModuleMetadata::load(&meta_path)?;
                tracing::info!("loaded module metadata: {} from {:?}", name, meta_path);
                self.modules.insert(name.to_string(), metadata);
                return Ok(self.modules.get(name).unwrap());
            }
        }

        anyhow::bail!("module not found: {}", name)
    }

    pub fn get_module(&self, name: &str) -> Option<&ModuleMetadata> {
        self.modules.get(name)
    }

    pub fn resolve_symbol(&self, module: &str, path: &[&str]) -> Option<String> {
        let metadata = self.modules.get(module)?;
        let export = metadata.resolve(path)?;
        export.symbol.clone()
    }
}

impl Default for ModuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}
