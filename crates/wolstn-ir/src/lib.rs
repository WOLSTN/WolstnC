mod models;

pub use models::aliases::TypeAlias;
pub use models::classes::{Class, Interface, Method};
pub use models::enums::{Enum, EnumMember};
pub use models::file::{AstNode, File};
pub use models::functions::{BasicBlock, FuncBody, Function, Instr};
pub use models::imports::{Export, Import, ImportSpec};
pub use models::namespaces::{Namespace, NamespaceMember};
pub use models::program::Program;
pub use models::signatures::{Param, Signature};
pub use models::symbols::{Global, Symbol};
pub use models::types::{IndexInfo, Property, SigRef, Type};
pub use models::variables::Variable;

pub const VERSION: u32 = 1;
