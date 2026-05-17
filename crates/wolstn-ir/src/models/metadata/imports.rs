use serde::{Deserialize, Serialize};

use crate::models::de::deserialize_nullable_vec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Import {
    pub kind: String,
    #[serde(rename = "modulePath")]
    pub module_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub specifiers: Vec<ImportSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    #[serde(default, rename = "isTypeOnly")]
    pub is_type_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSpec {
    pub name: String,
    pub symbol: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Export {
    pub kind: String,
    pub name: String,
    pub symbol: String,
    #[serde(default)]
    pub is_default: bool,
}
