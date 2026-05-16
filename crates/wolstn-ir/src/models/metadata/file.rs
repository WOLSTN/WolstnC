use serde::{Deserialize, Serialize};

use crate::models::de::deserialize_nullable_vec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct File {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<AstNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AstNode {
    pub kind: String,
    pub pos: i64,
    pub end: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<AstNode>,
}
