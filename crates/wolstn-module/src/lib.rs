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
    use std::io::Write;

    fn create_test_metadata() -> ModuleMetadata {
        ModuleMetadata {
            name: "test_module".to_string(),
            version: "1.0.0".to_string(),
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
                        members.insert("error".to_string(), Export {
                            kind: ExportKind::Function,
                            symbol: Some("wolstn_console_error".to_string()),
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

                map.insert("process".to_string(), Export {
                    kind: ExportKind::Object,
                    symbol: None,
                    members: {
                        let mut members = HashMap::new();
                        members.insert("exit".to_string(), Export {
                            kind: ExportKind::Function,
                            symbol: Some("wolstn_process_exit".to_string()),
                            members: HashMap::new(),
                            params: vec![Param {
                                name: "code".to_string(),
                                ty: "number".to_string(),
                            }],
                            return_type: Some("void".to_string()),
                        });
                        members.insert("env".to_string(), Export {
                            kind: ExportKind::Object,
                            symbol: None,
                            members: {
                                let mut env_members = HashMap::new();
                                env_members.insert("get".to_string(), Export {
                                    kind: ExportKind::Function,
                                    symbol: Some("wolstn_process_env_get".to_string()),
                                    members: HashMap::new(),
                                    params: vec![Param {
                                        name: "key".to_string(),
                                        ty: "string".to_string(),
                                    }],
                                    return_type: Some("string".to_string()),
                                });
                                env_members
                            },
                            params: vec![],
                            return_type: None,
                        });
                        members
                    },
                    params: vec![],
                    return_type: None,
                });

                map.insert("MAX_VALUE".to_string(), Export {
                    kind: ExportKind::Variable,
                    symbol: Some("wolstn_max_value".to_string()),
                    members: HashMap::new(),
                    params: vec![],
                    return_type: None,
                });

                map.insert("MyClass".to_string(), Export {
                    kind: ExportKind::Class,
                    symbol: Some("wolstn_my_class".to_string()),
                    members: {
                        let mut members = HashMap::new();
                        members.insert("new".to_string(), Export {
                            kind: ExportKind::Function,
                            symbol: Some("wolstn_my_class_new".to_string()),
                            members: HashMap::new(),
                            params: vec![],
                            return_type: Some("MyClass".to_string()),
                        });
                        members
                    },
                    params: vec![],
                    return_type: None,
                });

                map.insert("Utils".to_string(), Export {
                    kind: ExportKind::Namespace,
                    symbol: None,
                    members: {
                        let mut members = HashMap::new();
                        members.insert("helper".to_string(), Export {
                            kind: ExportKind::Function,
                            symbol: Some("wolstn_utils_helper".to_string()),
                            members: HashMap::new(),
                            params: vec![],
                            return_type: Some("void".to_string()),
                        });
                        members
                    },
                    params: vec![],
                    return_type: None,
                });

                map
            },
        }
    }

    mod metadata_tests {
        use super::*;

        #[test]
        fn test_metadata_serde() {
            let metadata = create_test_metadata();
            let json = serde_json::to_string_pretty(&metadata).unwrap();
            let parsed: ModuleMetadata = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.name, "test_module");
            assert_eq!(parsed.version, "1.0.0");
        }

        #[test]
        fn test_metadata_roundtrip_preserves_exports() {
            let metadata = create_test_metadata();
            let json = serde_json::to_string(&metadata).unwrap();
            let parsed: ModuleMetadata = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.exports.len(), metadata.exports.len());
            assert!(parsed.exports.contains_key("console"));
            assert!(parsed.exports.contains_key("process"));
        }

        #[test]
        fn test_export_kind_serde() {
            let kinds = vec![
                ("\"function\"", ExportKind::Function),
                ("\"object\"", ExportKind::Object),
                ("\"variable\"", ExportKind::Variable),
                ("\"class\"", ExportKind::Class),
                ("\"namespace\"", ExportKind::Namespace),
            ];
            for (json_str, expected) in kinds {
                let deserialized: ExportKind = serde_json::from_str(json_str).unwrap();
                assert_eq!(deserialized, expected);
                let serialized = serde_json::to_string(&expected).unwrap();
                assert_eq!(serialized, json_str);
            }
        }

        #[test]
        fn test_param_serde() {
            let param = Param {
                name: "test".to_string(),
                ty: "number".to_string(),
            };
            let json = serde_json::to_string(&param).unwrap();
            let parsed: Param = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.name, "test");
            assert_eq!(parsed.ty, "number");
        }

        #[test]
        fn test_export_serde() {
            let export = Export {
                kind: ExportKind::Function,
                symbol: Some("test_func".to_string()),
                members: HashMap::new(),
                params: vec![Param {
                    name: "x".to_string(),
                    ty: "number".to_string(),
                }],
                return_type: Some("void".to_string()),
            };
            let json = serde_json::to_string(&export).unwrap();
            let parsed: Export = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.kind, ExportKind::Function);
            assert_eq!(parsed.symbol, Some("test_func".to_string()));
            assert_eq!(parsed.params.len(), 1);
            assert_eq!(parsed.return_type, Some("void".to_string()));
        }

        #[test]
        fn test_export_with_members_serde() {
            let mut members = HashMap::new();
            members.insert("child".to_string(), Export {
                kind: ExportKind::Function,
                symbol: Some("child_func".to_string()),
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            });
            let export = Export {
                kind: ExportKind::Object,
                symbol: None,
                members,
                params: vec![],
                return_type: None,
            };
            let json = serde_json::to_string(&export).unwrap();
            let parsed: Export = serde_json::from_str(&json).unwrap();
            assert!(parsed.members.contains_key("child"));
        }
    }

    mod load_save_tests {
        use super::*;
        use std::fs;

        #[test]
        fn test_save_and_load_metadata() {
            let metadata = create_test_metadata();
            let temp_path = std::env::temp_dir().join("test_metadata.json");
            
            metadata.save(&temp_path).unwrap();
            let loaded = ModuleMetadata::load(&temp_path).unwrap();
            
            assert_eq!(loaded.name, metadata.name);
            assert_eq!(loaded.version, metadata.version);
            assert_eq!(loaded.exports.len(), metadata.exports.len());
            
            fs::remove_file(&temp_path).ok();
        }

        #[test]
        fn test_load_nonexistent_file() {
            let path = std::env::temp_dir().join("nonexistent_file.json");
            let result = ModuleMetadata::load(&path);
            assert!(result.is_err());
        }

        #[test]
        fn test_load_invalid_json() {
            let temp_path = std::env::temp_dir().join("invalid.json");
            let mut file = fs::File::create(&temp_path).unwrap();
            file.write_all(b"invalid json content").unwrap();
            
            let result = ModuleMetadata::load(&temp_path);
            assert!(result.is_err());
            
            fs::remove_file(&temp_path).ok();
        }
    }

    mod resolve_tests {
        use super::*;

        #[test]
        fn test_resolve_single_level() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["console"]);
            assert!(result.is_some());
            assert_eq!(result.unwrap().kind, ExportKind::Object);
        }

        #[test]
        fn test_resolve_two_levels() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["console", "log"]);
            assert!(result.is_some());
            assert_eq!(result.unwrap().kind, ExportKind::Function);
            assert_eq!(result.unwrap().symbol, Some("wolstn_console_log".to_string()));
        }

        #[test]
        fn test_resolve_three_levels() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["process", "env", "get"]);
            assert!(result.is_some());
            assert_eq!(result.unwrap().kind, ExportKind::Function);
            assert_eq!(result.unwrap().symbol, Some("wolstn_process_env_get".to_string()));
        }

        #[test]
        fn test_resolve_empty_path() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&[]);
            assert!(result.is_none());
        }

        #[test]
        fn test_resolve_nonexistent_top_level() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["nonexistent"]);
            assert!(result.is_none());
        }

        #[test]
        fn test_resolve_nonexistent_nested() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["console", "nonexistent"]);
            assert!(result.is_none());
        }

        #[test]
        fn test_resolve_nonexistent_deep_nested() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["process", "env", "nonexistent"]);
            assert!(result.is_none());
        }

        #[test]
        fn test_resolve_variable() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["MAX_VALUE"]);
            assert!(result.is_some());
            assert_eq!(result.unwrap().kind, ExportKind::Variable);
        }

        #[test]
        fn test_resolve_class() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["MyClass"]);
            assert!(result.is_some());
            assert_eq!(result.unwrap().kind, ExportKind::Class);
        }

        #[test]
        fn test_resolve_namespace() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["Utils", "helper"]);
            assert!(result.is_some());
            assert_eq!(result.unwrap().kind, ExportKind::Function);
        }

        #[test]
        fn test_resolve_returns_correct_params() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["console", "log"]);
            assert!(result.is_some());
            let export = result.unwrap();
            assert_eq!(export.params.len(), 1);
            assert_eq!(export.params[0].name, "message");
            assert_eq!(export.params[0].ty, "string");
        }

        #[test]
        fn test_resolve_returns_correct_return_type() {
            let metadata = create_test_metadata();
            let result = metadata.resolve(&["process", "env", "get"]);
            assert!(result.is_some());
            let export = result.unwrap();
            assert_eq!(export.return_type, Some("string".to_string()));
        }
    }

    mod export_kind_tests {
        use super::*;

        #[test]
        fn test_export_kind_function() {
            let export = Export {
                kind: ExportKind::Function,
                symbol: Some("func".to_string()),
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            };
            assert_eq!(export.kind, ExportKind::Function);
        }

        #[test]
        fn test_export_kind_object() {
            let export = Export {
                kind: ExportKind::Object,
                symbol: None,
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            };
            assert_eq!(export.kind, ExportKind::Object);
        }

        #[test]
        fn test_export_kind_variable() {
            let export = Export {
                kind: ExportKind::Variable,
                symbol: Some("var".to_string()),
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            };
            assert_eq!(export.kind, ExportKind::Variable);
        }

        #[test]
        fn test_export_kind_class() {
            let export = Export {
                kind: ExportKind::Class,
                symbol: Some("class".to_string()),
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            };
            assert_eq!(export.kind, ExportKind::Class);
        }

        #[test]
        fn test_export_kind_namespace() {
            let export = Export {
                kind: ExportKind::Namespace,
                symbol: None,
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            };
            assert_eq!(export.kind, ExportKind::Namespace);
        }

        #[test]
        fn test_export_kind_equality() {
            assert_eq!(ExportKind::Function, ExportKind::Function);
            assert_ne!(ExportKind::Function, ExportKind::Object);
        }
    }

    mod edge_case_tests {
        use super::*;

        #[test]
        fn test_empty_exports() {
            let metadata = ModuleMetadata {
                name: "empty".to_string(),
                version: "0.0.1".to_string(),
                exports: HashMap::new(),
            };
            let result = metadata.resolve(&["anything"]);
            assert!(result.is_none());
        }

        #[test]
        fn test_export_with_empty_members() {
            let export = Export {
                kind: ExportKind::Object,
                symbol: None,
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            };
            assert!(export.members.is_empty());
        }

        #[test]
        fn test_export_with_multiple_params() {
            let export = Export {
                kind: ExportKind::Function,
                symbol: Some("multi".to_string()),
                members: HashMap::new(),
                params: vec![
                    Param { name: "a".to_string(), ty: "number".to_string() },
                    Param { name: "b".to_string(), ty: "string".to_string() },
                    Param { name: "c".to_string(), ty: "boolean".to_string() },
                ],
                return_type: Some("void".to_string()),
            };
            assert_eq!(export.params.len(), 3);
        }

        #[test]
        fn test_deeply_nested_exports() {
            let mut level3 = HashMap::new();
            level3.insert("deep".to_string(), Export {
                kind: ExportKind::Function,
                symbol: Some("deep_func".to_string()),
                members: HashMap::new(),
                params: vec![],
                return_type: None,
            });
            
            let mut level2 = HashMap::new();
            level2.insert("level3".to_string(), Export {
                kind: ExportKind::Object,
                symbol: None,
                members: level3,
                params: vec![],
                return_type: None,
            });
            
            let mut level1 = HashMap::new();
            level1.insert("level2".to_string(), Export {
                kind: ExportKind::Object,
                symbol: None,
                members: level2,
                params: vec![],
                return_type: None,
            });
            
            let metadata = ModuleMetadata {
                name: "nested".to_string(),
                version: "1.0.0".to_string(),
                exports: {
                    let mut map = HashMap::new();
                    map.insert("level1".to_string(), Export {
                        kind: ExportKind::Object,
                        symbol: None,
                        members: level1,
                        params: vec![],
                        return_type: None,
                    });
                    map
                },
            };
            
            let result = metadata.resolve(&["level1", "level2", "level3", "deep"]);
            assert!(result.is_some());
            assert_eq!(result.unwrap().symbol, Some("deep_func".to_string()));
        }

        #[test]
        fn test_special_characters_in_names() {
            let metadata = ModuleMetadata {
                name: "test".to_string(),
                version: "1.0.0".to_string(),
                exports: {
                    let mut map = HashMap::new();
                    map.insert("my-function".to_string(), Export {
                        kind: ExportKind::Function,
                        symbol: Some("my_function".to_string()),
                        members: HashMap::new(),
                        params: vec![],
                        return_type: None,
                    });
                    map.insert("_private".to_string(), Export {
                        kind: ExportKind::Variable,
                        symbol: Some("_private".to_string()),
                        members: HashMap::new(),
                        params: vec![],
                        return_type: None,
                    });
                    map
                },
            };
            
            assert!(metadata.resolve(&["my-function"]).is_some());
            assert!(metadata.resolve(&["_private"]).is_some());
        }
    }
}
