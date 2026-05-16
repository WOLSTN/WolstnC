use serde::{Deserialize, Serialize};

use crate::models::core::types::Property;
use crate::models::de::deserialize_nullable_vec;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Class {
    pub name: String,
    pub symbol: String,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub type_params: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_class: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub implements: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<Property>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<Method>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constructor: Option<Box<Method>>,
    #[serde(default)]
    pub is_abstract: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Interface {
    pub name: String,
    pub symbol: String,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub type_params: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub extends: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<Property>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<Method>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub call_sigs: Vec<crate::models::core::types::SigRef>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub construct_sigs: Vec<crate::models::core::types::SigRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Method {
    pub name: String,
    pub symbol: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<crate::models::metadata::signatures::Param>,
    #[serde(default, deserialize_with = "deserialize_nullable_vec", skip_serializing_if = "Vec::is_empty")]
    pub type_params: Vec<String>,
    #[serde(default)]
    pub is_static: bool,
    #[serde(default)]
    pub is_abstract: bool,
    #[serde(default)]
    pub is_private: bool,
    #[serde(default)]
    pub is_protected: bool,
    #[serde(default)]
    pub is_optional: bool,
    #[serde(default)]
    pub is_async: bool,
    #[serde(default)]
    pub is_generator: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}
