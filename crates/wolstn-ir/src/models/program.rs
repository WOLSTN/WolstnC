use serde::{Deserialize, Serialize};

use super::de::deserialize_nullable_vec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub version: u32,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub files: Vec<super::file::File>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub types: Vec<super::types::Type>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub symbols: Vec<super::symbols::Symbol>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub signatures: Vec<super::signatures::Signature>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub globals: Vec<super::symbols::Global>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub classes: Vec<super::classes::Class>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub interfaces: Vec<super::classes::Interface>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub enums: Vec<super::enums::Enum>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub type_aliases: Vec<super::aliases::TypeAlias>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub namespaces: Vec<super::namespaces::Namespace>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub imports: Vec<super::imports::Import>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub exports: Vec<super::imports::Export>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub functions: Vec<super::functions::Function>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec")]
    pub variables: Vec<super::variables::Variable>,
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
