use serde::{Deserialize, Serialize};

use crate::de::deserialize_nullable_vec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub version: u32,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub files: Vec<crate::file::File>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub types: Vec<crate::types::Type>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub symbols: Vec<crate::symbols::Symbol>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub signatures: Vec<crate::signatures::Signature>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub globals: Vec<crate::symbols::Global>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub classes: Vec<crate::classes::Class>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub interfaces: Vec<crate::classes::Interface>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub enums: Vec<crate::enums::Enum>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub type_aliases: Vec<crate::aliases::TypeAlias>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub namespaces: Vec<crate::namespaces::Namespace>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub imports: Vec<crate::imports::Import>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub exports: Vec<crate::imports::Export>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub functions: Vec<crate::functions::Function>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub variables: Vec<crate::variables::Variable>,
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
