mod models;

pub use models::core::aliases::TypeAlias;
pub use models::core::enums::{Enum, EnumMember};
pub use models::core::types::{IndexInfo, Property, SigRef, Type};
pub use models::metadata::file::{AstNode, File};
pub use models::metadata::imports::{Export, Import, ImportSpec};
pub use models::metadata::signatures::{Param, Signature};
pub use models::metadata::symbols::{Global, Symbol};
pub use models::program::Program;
pub use models::structure::classes::{Class, Interface, Method};
pub use models::structure::functions::{BasicBlock, FuncBody, Function, Instr};
pub use models::structure::namespaces::{Namespace, NamespaceMember};
pub use models::structure::variables::Variable;

pub const VERSION: u32 = 1;
