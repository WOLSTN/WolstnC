use serde::{Deserialize, Serialize};

use crate::models::de::deserialize_nullable_vec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub version: u32,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub files: Vec<crate::models::metadata::file::File>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub types: Vec<crate::models::core::types::Type>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub symbols: Vec<crate::models::metadata::symbols::Symbol>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub signatures: Vec<crate::models::metadata::signatures::Signature>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub globals: Vec<crate::models::metadata::symbols::Global>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub classes: Vec<crate::models::structure::classes::Class>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub interfaces: Vec<crate::models::structure::classes::Interface>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub enums: Vec<crate::models::core::enums::Enum>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub type_aliases: Vec<crate::models::core::aliases::TypeAlias>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub namespaces: Vec<crate::models::structure::namespaces::Namespace>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub imports: Vec<crate::models::metadata::imports::Import>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub exports: Vec<crate::models::metadata::imports::Export>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub functions: Vec<crate::models::structure::functions::Function>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub variables: Vec<crate::models::structure::variables::Variable>,
}

impl Program {
    pub fn from_json(data: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(data)
    }

    pub fn from_json_str(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    pub fn to_json(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }

    pub fn to_json_pretty(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(self)
    }
}
