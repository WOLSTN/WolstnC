use serde::{Deserialize, Serialize};

use crate::models::de::deserialize_nullable_vec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Namespace {
    pub name: String,
    pub symbol: String,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<NamespaceMember>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamespaceMember {
    pub kind: String,
    pub name: String,
    pub symbol: String,
}
