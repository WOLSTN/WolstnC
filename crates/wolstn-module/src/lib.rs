use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleMetadata {
    pub name: String,
    pub version: String,
    pub exports: HashMap<String, Export>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Export {
    #[serde(rename = "type")]
    pub kind: ExportKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub members: HashMap<String, Export>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Param>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ExportKind {
    Function,
    Object,
    Variable,
    Class,
    Namespace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
}

impl ModuleMetadata {
    pub fn load(path: &std::path::Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let metadata: ModuleMetadata = serde_json::from_str(&content)?;
        Ok(metadata)
    }

    pub fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    pub fn resolve(&self, path: &[&str]) -> Option<&Export> {
        if path.is_empty() {
            return None;
        }
        
        let first = self.exports.get(path[0])?;
        
        if path.len() == 1 {
            return Some(first);
        }
        
        let mut current = first;
        for part in &path[1..] {
            current = current.members.get(*part)?;
        }
        Some(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_serde() {
        let metadata = ModuleMetadata {
            name: "wolstn".to_string(),
            version: "0.1.0".to_string(),
            exports: {
                let mut map = HashMap::new();
                map.insert("console".to_string(), Export {
                    kind: ExportKind::Object,
                    symbol: None,
                    members: {
                        let mut members = HashMap::new();
                        members.insert("log".to_string(), Export {
                            kind: ExportKind::Function,
                            symbol: Some("wolstn_console_log".to_string()),
                            members: HashMap::new(),
                            params: vec![Param {
                                name: "message".to_string(),
                                ty: "string".to_string(),
                            }],
                            return_type: Some("void".to_string()),
                        });
                        members
                    },
                    params: vec![],
                    return_type: None,
                });
                map
            },
        };

        let json = serde_json::to_string_pretty(&metadata).unwrap();
        println!("{}", json);
        
        let parsed: ModuleMetadata = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.name, "wolstn");
    }
}
