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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    mod type_tests {
        use super::*;

        #[test]
        fn test_type_deserialize_basic() {
            let json = json!({
                "id": "t1",
                "kind": "number"
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.id, "t1");
            assert_eq!(ty.kind, "number");
            assert_eq!(ty.flags, 0);
            assert!(ty.name.is_none());
        }

        #[test]
        fn test_type_deserialize_with_name() {
            let json = json!({
                "id": "t2",
                "kind": "string",
                "name": "MyString"
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.id, "t2");
            assert_eq!(ty.kind, "string");
            assert_eq!(ty.name, Some("MyString".to_string()));
        }

        #[test]
        fn test_type_deserialize_with_flags() {
            let json = json!({
                "id": "t3",
                "kind": "object",
                "flags": 42
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.flags, 42);
        }

        #[test]
        fn test_type_deserialize_with_types() {
            let json = json!({
                "id": "t4",
                "kind": "union",
                "types": ["t1", "t2"]
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.types.len(), 2);
            assert_eq!(ty.types[0], "t1");
            assert_eq!(ty.types[1], "t2");
        }

        #[test]
        fn test_type_deserialize_with_properties() {
            let json = json!({
                "id": "t5",
                "kind": "object",
                "properties": [
                    {"name": "x", "type": "t1", "is_optional": false},
                    {"name": "y", "type": "t2", "is_optional": true}
                ]
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.properties.len(), 2);
            assert_eq!(ty.properties[0].name, "x");
            assert!(!ty.properties[0].is_optional);
            assert!(ty.properties[1].is_optional);
        }

        #[test]
        fn test_type_deserialize_conditional() {
            let json = json!({
                "id": "t6",
                "kind": "conditional",
                "check_type": "t1",
                "extends_type": "t2",
                "true_type": "t3",
                "false_type": "t4"
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.check_type, Some("t1".to_string()));
            assert_eq!(ty.extends_type, Some("t2".to_string()));
            assert_eq!(ty.true_type, Some("t3".to_string()));
            assert_eq!(ty.false_type, Some("t4".to_string()));
        }

        #[test]
        fn test_type_deserialize_with_type_params() {
            let json = json!({
                "id": "t7",
                "kind": "generic",
                "type_params": ["T", "U"],
                "type_args": ["t1", "t2"]
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.type_params.len(), 2);
            assert_eq!(ty.type_args.len(), 2);
        }

        #[test]
        fn test_type_deserialize_with_index_infos() {
            let json = json!({
                "id": "t8",
                "kind": "object",
                "index_infos": [
                    {"key_type": "string", "value_type": "t1", "is_readonly": false}
                ]
            });
            let ty: Type = serde_json::from_value(json).unwrap();
            assert_eq!(ty.index_infos.len(), 1);
            assert_eq!(ty.index_infos[0].key_type, "string");
            assert_eq!(ty.index_infos[0].value_type, "t1");
        }

        #[test]
        fn test_type_roundtrip() {
            let original = Type {
                id: "t1".to_string(),
                kind: "number".to_string(),
                flags: 0,
                name: Some("Test".to_string()),
                object_flags: None,
                value: None,
                types: vec![],
                target: None,
                constraint: None,
                default: None,
                type_args: vec![],
                type_params: vec![],
                object_type: None,
                index_type: None,
                check_type: None,
                extends_type: None,
                true_type: None,
                false_type: None,
                properties: vec![],
                signatures: vec![],
                base_types: vec![],
                index_infos: vec![],
                is_readonly: false,
                is_this_type: false,
                texts: vec![],
                element_flags: vec![],
            };
            let json = serde_json::to_value(&original).unwrap();
            let deserialized: Type = serde_json::from_value(json).unwrap();
            assert_eq!(original.id, deserialized.id);
            assert_eq!(original.kind, deserialized.kind);
            assert_eq!(original.name, deserialized.name);
        }

        #[test]
        fn test_property_deserialize() {
            let json = json!({
                "name": "test",
                "type": "t1",
                "is_optional": true,
                "is_readonly": true
            });
            let prop: Property = serde_json::from_value(json).unwrap();
            assert_eq!(prop.name, "test");
            assert_eq!(prop.r#type, Some("t1".to_string()));
            assert!(prop.is_optional);
            assert!(prop.is_readonly);
        }

        #[test]
        fn test_sigref_deserialize() {
            let json = json!({"id": "sig1"});
            let sig: SigRef = serde_json::from_value(json).unwrap();
            assert_eq!(sig.id, "sig1");
        }

        #[test]
        fn test_indexinfo_deserialize() {
            let json = json!({
                "key_type": "string",
                "value_type": "number",
                "is_readonly": true
            });
            let info: IndexInfo = serde_json::from_value(json).unwrap();
            assert_eq!(info.key_type, "string");
            assert_eq!(info.value_type, "number");
            assert!(info.is_readonly);
        }
    }

    mod function_tests {
        use super::*;

        #[test]
        fn test_function_deserialize_basic() {
            let json = json!({
                "name": "test",
                "symbol": "test_func"
            });
            let func: Function = serde_json::from_value(json).unwrap();
            assert_eq!(func.name, "test");
            assert_eq!(func.symbol, "test_func");
            assert!(func.parameters.is_empty());
            assert!(func.body.is_none());
        }

        #[test]
        fn test_function_deserialize_with_params() {
            let json = json!({
                "name": "add",
                "symbol": "add_func",
                "parameters": [
                    {"name": "a", "type": "number"},
                    {"name": "b", "type": "number"}
                ],
                "return_type": "number"
            });
            let func: Function = serde_json::from_value(json).unwrap();
            assert_eq!(func.parameters.len(), 2);
            assert_eq!(func.parameters[0].name, "a");
            assert_eq!(func.return_type, Some("number".to_string()));
        }

        #[test]
        fn test_function_deserialize_with_body() {
            let json = json!({
                "name": "main",
                "symbol": "main_func",
                "body": {
                    "blocks": [
                        {
                            "id": 0,
                            "label": "entry",
                            "instrs": [
                                {
                                    "id": "v1",
                                    "opcode": "literal",
                                    "type": "number",
                                    "value": 42
                                }
                            ]
                        }
                    ]
                }
            });
            let func: Function = serde_json::from_value(json).unwrap();
            assert!(func.body.is_some());
            let body = func.body.unwrap();
            assert_eq!(body.blocks.len(), 1);
            assert_eq!(body.blocks[0].id, 0);
            assert_eq!(body.blocks[0].instrs.len(), 1);
        }

        #[test]
        fn test_basic_block_deserialize() {
            let json = json!({
                "id": 1,
                "label": "loop_header",
                "preds": [0],
                "succs": [2, 3],
                "instrs": []
            });
            let block: BasicBlock = serde_json::from_value(json).unwrap();
            assert_eq!(block.id, 1);
            assert_eq!(block.label, Some("loop_header".to_string()));
            assert_eq!(block.preds, vec![0i64]);
            assert_eq!(block.succs, vec![2i64, 3i64]);
        }

        #[test]
        fn test_instr_deserialize() {
            let json = json!({
                "id": "v1",
                "opcode": "add",
                "type": "number",
                "operands": ["v2", "v3"]
            });
            let instr: Instr = serde_json::from_value(json).unwrap();
            assert_eq!(instr.id, "v1");
            assert_eq!(instr.opcode, "add");
            assert_eq!(instr.r#type, Some("number".to_string()));
            assert_eq!(instr.operands, vec!["v2", "v3"]);
        }

        #[test]
        fn test_instr_with_value() {
            let json = json!({
                "id": "v1",
                "opcode": "literal",
                "type": "number",
                "value": 42
            });
            let instr: Instr = serde_json::from_value(json).unwrap();
            assert_eq!(instr.value, Some(json!(42)));
        }

        #[test]
        fn test_function_with_type_params() {
            let json = json!({
                "name": "identity",
                "symbol": "identity_func",
                "type_params": ["T"],
                "parameters": [
                    {"name": "value", "type": "T"}
                ],
                "return_type": "T"
            });
            let func: Function = serde_json::from_value(json).unwrap();
            assert_eq!(func.type_params, vec!["T"]);
        }

        #[test]
        fn test_function_async_generator() {
            let json = json!({
                "name": "gen",
                "symbol": "gen_func",
                "is_async": true,
                "is_generator": true
            });
            let func: Function = serde_json::from_value(json).unwrap();
            assert!(func.is_async);
            assert!(func.is_generator);
        }
    }

    mod program_tests {
        use super::*;

        #[test]
        fn test_program_from_json_str() {
            let json_str = r#"{
                "version": 1,
                "files": [],
                "types": [],
                "symbols": [],
                "signatures": [],
                "globals": [],
                "classes": [],
                "interfaces": [],
                "enums": [],
                "type_aliases": [],
                "namespaces": [],
                "imports": [],
                "exports": [],
                "functions": [],
                "variables": []
            }"#;
            let program = Program::from_json_str(json_str).unwrap();
            assert_eq!(program.version, 1);
            assert!(program.files.is_empty());
            assert!(program.types.is_empty());
        }

        #[test]
        fn test_program_with_types() {
            let json_str = r#"{
                "version": 1,
                "types": [
                    {"id": "t1", "kind": "number"},
                    {"id": "t2", "kind": "string"}
                ]
            }"#;
            let program = Program::from_json_str(json_str).unwrap();
            assert_eq!(program.types.len(), 2);
            assert_eq!(program.types[0].id, "t1");
            assert_eq!(program.types[1].id, "t2");
        }

        #[test]
        fn test_program_with_functions() {
            let json_str = r#"{
                "version": 1,
                "functions": [
                    {
                        "name": "main",
                        "symbol": "main_func",
                        "body": {
                            "blocks": [
                                {
                                    "id": 0,
                                    "instrs": []
                                }
                            ]
                        }
                    }
                ]
            }"#;
            let program = Program::from_json_str(json_str).unwrap();
            assert_eq!(program.functions.len(), 1);
            assert_eq!(program.functions[0].name, "main");
        }

        #[test]
        fn test_program_to_json() {
            let program = Program {
                version: 1,
                files: vec![],
                types: vec![],
                symbols: vec![],
                signatures: vec![],
                globals: vec![],
                classes: vec![],
                interfaces: vec![],
                enums: vec![],
                type_aliases: vec![],
                namespaces: vec![],
                imports: vec![],
                exports: vec![],
                functions: vec![],
                variables: vec![],
            };
            let json = program.to_json().unwrap();
            let parsed: serde_json::Value = serde_json::from_slice(&json).unwrap();
            assert_eq!(parsed["version"], 1);
        }

        #[test]
        fn test_program_to_json_pretty() {
            let program = Program {
                version: 1,
                files: vec![],
                types: vec![],
                symbols: vec![],
                signatures: vec![],
                globals: vec![],
                classes: vec![],
                interfaces: vec![],
                enums: vec![],
                type_aliases: vec![],
                namespaces: vec![],
                imports: vec![],
                exports: vec![],
                functions: vec![],
                variables: vec![],
            };
            let json = program.to_json_pretty().unwrap();
            let json_str = String::from_utf8(json).unwrap();
            assert!(json_str.contains('\n'));
            assert!(json_str.contains("  "));
        }

        #[test]
        fn test_program_invalid_json() {
            let invalid_json = r#"{ invalid }"#;
            let result = Program::from_json_str(invalid_json);
            assert!(result.is_err());
        }

        #[test]
        fn test_program_missing_version() {
            let json_str = r#"{ "types": [] }"#;
            let result = Program::from_json_str(json_str);
            assert!(result.is_err());
        }
    }

    mod variable_tests {
        use super::*;

        #[test]
        fn test_variable_deserialize() {
            let json = json!({
                "name": "x",
                "symbol": "var_x",
                "type": "number",
                "is_const": true
            });
            let var: Variable = serde_json::from_value(json).unwrap();
            assert_eq!(var.name, "x");
            assert_eq!(var.symbol, "var_x");
            assert_eq!(var.r#type, Some("number".to_string()));
            assert!(var.is_const);
        }

        #[test]
        fn test_variable_optional_type() {
            let json = json!({
                "name": "y",
                "symbol": "var_y"
            });
            let var: Variable = serde_json::from_value(json).unwrap();
            assert!(var.r#type.is_none());
            assert!(!var.is_const);
        }
    }

    mod import_export_tests {
        use super::*;

        #[test]
        fn test_import_deserialize() {
            let json = json!({
                "kind": "module",
                "modulePath": "./utils",
                "specifiers": [
                    {"name": "helper", "symbol": "helper_func"}
                ]
            });
            let import: Import = serde_json::from_value(json).unwrap();
            assert_eq!(import.kind, "module");
            assert_eq!(import.module_path, "./utils");
            assert_eq!(import.specifiers.len(), 1);
        }

        #[test]
        fn test_import_type_only() {
            let json = json!({
                "kind": "type",
                "modulePath": "./types",
                "isTypeOnly": true
            });
            let import: Import = serde_json::from_value(json).unwrap();
            assert!(import.is_type_only);
        }

        #[test]
        fn test_export_deserialize() {
            let json = json!({
                "kind": "function",
                "name": "myFunc",
                "symbol": "my_func",
                "is_default": true
            });
            let export: Export = serde_json::from_value(json).unwrap();
            assert_eq!(export.kind, "function");
            assert_eq!(export.name, "myFunc");
            assert!(export.is_default);
        }
    }

    mod signature_tests {
        use super::*;

        #[test]
        fn test_param_deserialize() {
            let json = json!({
                "name": "x",
                "type": "number"
            });
            let param: Param = serde_json::from_value(json).unwrap();
            assert_eq!(param.name, "x");
            assert_eq!(param.r#type, Some("number".to_string()));
        }

        #[test]
        fn test_param_optional_type() {
            let json = json!({
                "name": "y"
            });
            let param: Param = serde_json::from_value(json).unwrap();
            assert!(param.r#type.is_none());
        }

        #[test]
        fn test_signature_deserialize() {
            let json = json!({
                "id": "sig1",
                "kind": "function",
                "parameters": [
                    {"name": "a", "type": "number"},
                    {"name": "b", "type": "string"}
                ],
                "return_type": "void"
            });
            let sig: Signature = serde_json::from_value(json).unwrap();
            assert_eq!(sig.id, "sig1");
            assert_eq!(sig.kind, "function");
            assert_eq!(sig.parameters.len(), 2);
            assert_eq!(sig.return_type, Some("void".to_string()));
        }

        #[test]
        fn test_signature_with_type_parameters() {
            let json = json!({
                "id": "sig2",
                "kind": "function",
                "type_parameters": ["T", "U"],
                "parameters": [
                    {"name": "value", "type": "T"}
                ],
                "return_type": "T"
            });
            let sig: Signature = serde_json::from_value(json).unwrap();
            assert_eq!(sig.type_parameters.len(), 2);
        }

        #[test]
        fn test_signature_with_rest() {
            let json = json!({
                "id": "sig3",
                "kind": "function",
                "has_rest": true
            });
            let sig: Signature = serde_json::from_value(json).unwrap();
            assert!(sig.has_rest);
        }
    }

    mod enum_tests {
        use super::*;

        #[test]
        fn test_enum_deserialize() {
            let json = json!({
                "name": "Color",
                "symbol": "Color",
                "members": [
                    {"name": "Red", "symbol": "Color_Red", "value": 0},
                    {"name": "Green", "symbol": "Color_Green", "value": 1},
                    {"name": "Blue", "symbol": "Color_Blue", "value": 2}
                ]
            });
            let enum_def: Enum = serde_json::from_value(json).unwrap();
            assert_eq!(enum_def.name, "Color");
            assert_eq!(enum_def.members.len(), 3);
        }

        #[test]
        fn test_enum_member_deserialize() {
            let json = json!({
                "name": "Red",
                "symbol": "Color_Red",
                "value": 0
            });
            let member: EnumMember = serde_json::from_value(json).unwrap();
            assert_eq!(member.name, "Red");
            assert_eq!(member.value, Some(json!(0)));
        }

        #[test]
        fn test_enum_member_string_value() {
            let json = json!({
                "name": "Small",
                "symbol": "Size_Small",
                "value": "S"
            });
            let member: EnumMember = serde_json::from_value(json).unwrap();
            assert_eq!(member.value, Some(json!("S")));
        }

        #[test]
        fn test_enum_member_no_value() {
            let json = json!({
                "name": "None",
                "symbol": "Option_None"
            });
            let member: EnumMember = serde_json::from_value(json).unwrap();
            assert!(member.value.is_none());
        }

        #[test]
        fn test_enum_const() {
            let json = json!({
                "name": "Direction",
                "symbol": "Direction",
                "is_const": true,
                "members": []
            });
            let enum_def: Enum = serde_json::from_value(json).unwrap();
            assert!(enum_def.is_const);
        }
    }

    mod class_tests {
        use super::*;

        #[test]
        fn test_class_deserialize() {
            let json = json!({
                "name": "Point",
                "symbol": "Point",
                "type_params": ["T"],
                "base_class": "Base",
                "implements": ["Serializable"],
                "members": []
            });
            let class: Class = serde_json::from_value(json).unwrap();
            assert_eq!(class.name, "Point");
            assert_eq!(class.type_params, vec!["T"]);
            assert_eq!(class.base_class, Some("Base".to_string()));
            assert_eq!(class.implements, vec!["Serializable".to_string()]);
        }

        #[test]
        fn test_class_no_base() {
            let json = json!({
                "name": "Standalone",
                "symbol": "Standalone"
            });
            let class: Class = serde_json::from_value(json).unwrap();
            assert!(class.base_class.is_none());
            assert!(class.implements.is_empty());
        }

        #[test]
        fn test_class_abstract() {
            let json = json!({
                "name": "AbstractBase",
                "symbol": "AbstractBase",
                "is_abstract": true
            });
            let class: Class = serde_json::from_value(json).unwrap();
            assert!(class.is_abstract);
        }

        #[test]
        fn test_interface_deserialize() {
            let json = json!({
                "name": "Serializable",
                "symbol": "Serializable",
                "extends": ["BaseInterface"]
            });
            let iface: Interface = serde_json::from_value(json).unwrap();
            assert_eq!(iface.name, "Serializable");
            assert_eq!(iface.extends, vec!["BaseInterface".to_string()]);
        }

        #[test]
        fn test_method_deserialize() {
            let json = json!({
                "name": "getValue",
                "symbol": "MyClass_getValue",
                "return_type": "number",
                "is_static": true,
                "is_async": true
            });
            let method: Method = serde_json::from_value(json).unwrap();
            assert_eq!(method.name, "getValue");
            assert_eq!(method.return_type, Some("number".to_string()));
            assert!(method.is_static);
            assert!(method.is_async);
        }
    }

    mod namespace_tests {
        use super::*;

        #[test]
        fn test_namespace_deserialize() {
            let json = json!({
                "name": "Utils",
                "symbol": "Utils",
                "members": []
            });
            let ns: Namespace = serde_json::from_value(json).unwrap();
            assert_eq!(ns.name, "Utils");
        }
    }

    mod symbol_tests {
        use super::*;

        #[test]
        fn test_symbol_deserialize() {
            let json = json!({
                "id": "sym1",
                "name": "mySymbol",
                "kind": "function"
            });
            let sym: Symbol = serde_json::from_value(json).unwrap();
            assert_eq!(sym.id, "sym1");
            assert_eq!(sym.name, "mySymbol");
            assert_eq!(sym.kind, "function");
        }

        #[test]
        fn test_symbol_with_type() {
            let json = json!({
                "id": "sym2",
                "name": "myVar",
                "kind": "variable",
                "type": "number"
            });
            let sym: Symbol = serde_json::from_value(json).unwrap();
            assert_eq!(sym.r#type, Some("number".to_string()));
        }

        #[test]
        fn test_symbol_with_parent() {
            let json = json!({
                "id": "sym3",
                "name": "child",
                "kind": "property",
                "parent": "parent_id"
            });
            let sym: Symbol = serde_json::from_value(json).unwrap();
            assert_eq!(sym.parent, Some("parent_id".to_string()));
        }

        #[test]
        fn test_global_deserialize() {
            let json = json!({
                "name": "globalVar",
                "symbol": "globalVar"
            });
            let global: Global = serde_json::from_value(json).unwrap();
            assert_eq!(global.name, "globalVar");
            assert_eq!(global.symbol, "globalVar");
        }
    }

    mod type_alias_tests {
        use super::*;

        #[test]
        fn test_type_alias_deserialize() {
            let json = json!({
                "name": "MyType",
                "symbol": "MyType",
                "target": "number"
            });
            let alias: TypeAlias = serde_json::from_value(json).unwrap();
            assert_eq!(alias.name, "MyType");
            assert_eq!(alias.target, Some("number".to_string()));
        }

        #[test]
        fn test_type_alias_with_params() {
            let json = json!({
                "name": "Container",
                "symbol": "Container",
                "type_params": ["T"],
                "target": "T[]"
            });
            let alias: TypeAlias = serde_json::from_value(json).unwrap();
            assert_eq!(alias.type_params, vec!["T".to_string()]);
        }
    }

    mod file_tests {
        use super::*;

        #[test]
        fn test_file_deserialize() {
            let json = json!({
                "path": "main.ts",
                "source": "console.log('hello')"
            });
            let file: File = serde_json::from_value(json).unwrap();
            assert_eq!(file.path, "main.ts");
            assert_eq!(file.source, Some("console.log('hello')".to_string()));
        }

        #[test]
        fn test_file_no_source() {
            let json = json!({
                "path": "lib.ts"
            });
            let file: File = serde_json::from_value(json).unwrap();
            assert!(file.source.is_none());
        }

        #[test]
        fn test_ast_node_deserialize() {
            let json = json!({
                "kind": "function",
                "pos": 0,
                "end": 100
            });
            let node: AstNode = serde_json::from_value(json).unwrap();
            assert_eq!(node.kind, "function");
            assert_eq!(node.pos, 0);
            assert_eq!(node.end, 100);
        }

        #[test]
        fn test_ast_node_with_type() {
            let json = json!({
                "kind": "variable",
                "pos": 10,
                "end": 20,
                "type": "number"
            });
            let node: AstNode = serde_json::from_value(json).unwrap();
            assert_eq!(node.r#type, Some("number".to_string()));
        }

        #[test]
        fn test_ast_node_with_children() {
            let json = json!({
                "kind": "block",
                "pos": 0,
                "end": 100,
                "children": [
                    {"kind": "statement", "pos": 10, "end": 20}
                ]
            });
            let node: AstNode = serde_json::from_value(json).unwrap();
            assert_eq!(node.children.len(), 1);
        }
    }

    mod version_tests {
        use super::*;

        #[test]
        fn test_version_constant() {
            assert_eq!(VERSION, 1);
        }
    }
}
