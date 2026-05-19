use anyhow::Result;
use cranelift::prelude::{types, Block, FloatCC, FunctionBuilder, InstBuilder, IntCC, Value};
use cranelift_module::{DataDescription, FuncId, Linkage, Module};
use cranelift_object::ObjectModule;
use std::collections::HashMap;
use wolstn_ir::{BasicBlock, Function as IrFunction, Instr, Type};
use wolstn_module::ExportKind;

use crate::internal::backend::types::map_type;
use crate::internal::core::module_registry::ModuleRegistry;

pub struct FunctionLowerer<'a> {
    module: &'a mut ObjectModule,
    string_literals: &'a mut HashMap<String, cranelift_module::DataId>,
    module_registry: &'a ModuleRegistry,
    imports: &'a HashMap<String, Vec<String>>,
    local_funcs: &'a HashMap<String, cranelift_module::FuncId>,
    types: &'a HashMap<String, String>,
    blocks: HashMap<i64, Block>,
    label_to_block: HashMap<String, Block>,
    values: HashMap<String, Value>,
    value_types: HashMap<String, String>,
    literal_values: HashMap<String, String>,
    prop_names: HashMap<String, String>,
    prop_base_idents: HashMap<String, String>,
    ident_names: HashMap<String, String>,
    imported_idents: HashMap<String, String>,
    extern_funcs: HashMap<String, FuncId>,
    has_terminator: bool,
}

impl<'a> FunctionLowerer<'a> {
    pub fn new(
        module: &'a mut ObjectModule,
        string_literals: &'a mut HashMap<String, cranelift_module::DataId>,
        module_registry: &'a ModuleRegistry,
        imports: &'a HashMap<String, Vec<String>>,
        local_funcs: &'a HashMap<String, cranelift_module::FuncId>,
        types: &'a HashMap<String, String>,
    ) -> Self {
        Self {
            module,
            string_literals,
            module_registry,
            imports,
            local_funcs,
            types,
            blocks: HashMap::new(),
            label_to_block: HashMap::new(),
            values: HashMap::new(),
            value_types: HashMap::new(),
            literal_values: HashMap::new(),
            prop_names: HashMap::new(),
            prop_base_idents: HashMap::new(),
            ident_names: HashMap::new(),
            imported_idents: HashMap::new(),
            extern_funcs: HashMap::new(),
            has_terminator: false,
        }
    }

    pub fn lower(&mut self, builder: &mut FunctionBuilder, func: &IrFunction) -> Result<()> {
        if let Some(body) = &func.body {
            for bb in &body.blocks {
                let block = builder.create_block();
                self.blocks.insert(bb.id, block);
                if let Some(label) = &bb.label {
                    let unique_key = format!("{}_{}", label, bb.id);
                    self.label_to_block.insert(unique_key, block);
                    self.label_to_block.insert(label.clone(), block);
                }
            }

            let mut block_preds: std::collections::HashMap<i64, Vec<i64>> = std::collections::HashMap::new();
            for bb in &body.blocks {
                for &pred_id in &bb.preds {
                    block_preds.entry(bb.id).or_default().push(pred_id);
                }
            }

            for bb in &body.blocks {
                self.has_terminator = false;
                self.lower_block(builder, bb)?;
            }
        }
        Ok(())
    }

    fn lower_block(&mut self, builder: &mut FunctionBuilder, bb: &BasicBlock) -> Result<()> {
        let block = self.blocks.get(&bb.id).copied().unwrap();

        builder.switch_to_block(block);
        
        if bb.preds.len() <= 1 {
            builder.seal_block(block);
        }

        for instr in &bb.instrs {
            if self.has_terminator {
                break;
            }
            self.lower_instr_with_succs(builder, instr, &bb.succs)?;
        }

        if !self.has_terminator {
            builder.ins().return_(&[]);
        }
        
        if bb.preds.len() > 1 {
            builder.seal_block(block);
        }

        Ok(())
    }

    fn lower_instr_with_succs(&mut self, builder: &mut FunctionBuilder, instr: &Instr, succs: &[i64]) -> Result<()> {
        match instr.opcode.as_str() {
            "br" => self.lower_br_with_succs(builder, instr, succs),
            "jmp" => self.lower_jmp_with_succs(builder, instr, succs),
            _ => self.lower_instr(builder, instr),
        }
    }

    fn lower_jmp_with_succs(&mut self, builder: &mut FunctionBuilder, instr: &Instr, succs: &[i64]) -> Result<()> {
        self.has_terminator = true;
        if let Some(target) = instr.operands.first() {
            tracing::info!("lower_jmp: instr.id={}, target={}, succs={:?}", instr.id, target, succs);
            
            let target_block = if let Ok(target_id) = target.parse::<i64>() {
                self.blocks.get(&target_id).copied()
            } else if succs.len() == 1 {
                let target_id = succs[0];
                let unique_key = format!("{}_{}", target, target_id);
                self.label_to_block.get(&unique_key).copied()
                    .or_else(|| self.label_to_block.get(target).copied())
                    .or_else(|| self.blocks.get(&target_id).copied())
            } else {
                self.label_to_block.get(target).copied()
            };

            if let Some(target_block) = target_block {
                tracing::info!("lower_jmp: jumping to block {:?}", target_block);
                builder.ins().jump(target_block, &[]);
            } else {
                tracing::warn!("lower_jmp: target block not found for {}", target);
            }
        } else {
            tracing::warn!("lower_jmp: no target operand");
        }
        Ok(())
    }

    fn lower_br_with_succs(&mut self, builder: &mut FunctionBuilder, instr: &Instr, succs: &[i64]) -> Result<()> {
        self.has_terminator = true;
        if instr.operands.len() >= 3 {
            if let Some(&cond_val) = self.values.get(&instr.operands[0]) {
                let cond_type_id = self.value_types.get(&instr.operands[0]).cloned().unwrap_or_default();
                let cond_kind = self.types.get(&cond_type_id).cloned().unwrap_or_default();
                
                tracing::info!("lower_br: cond_id={}, cond_type_id={}, cond_kind={}, instr.id={}, succs={:?}", instr.operands[0], cond_type_id, cond_kind, instr.id, succs);
                
                let cond_i64 = if cond_kind == "number" || cond_kind == "literal" {
                    builder.ins().fcvt_to_sint_sat(types::I64, cond_val)
                } else if cond_kind == "boolean" || cond_kind == "bool" {
                    cond_val
                } else if cond_kind.is_empty() {
                    builder.ins().fcvt_to_sint_sat(types::I64, cond_val)
                } else {
                    cond_val
                };
                
                let then_target = &instr.operands[1];
                let else_target = &instr.operands[2];

                let then_block = if succs.len() >= 2 {
                    let then_id = succs[0];
                    let unique_key = format!("{}_{}", then_target, then_id);
                    self.label_to_block.get(&unique_key).copied()
                        .or_else(|| self.blocks.get(&then_id).copied())
                } else {
                    self.label_to_block.get(then_target).copied()
                        .or_else(|| then_target.parse::<i64>().ok().and_then(|id| self.blocks.get(&id).copied()))
                };
                
                let else_block = if succs.len() >= 2 {
                    let else_id = succs[1];
                    let unique_key = format!("{}_{}", else_target, else_id);
                    self.label_to_block.get(&unique_key).copied()
                        .or_else(|| self.blocks.get(&else_id).copied())
                } else {
                    self.label_to_block.get(else_target).copied()
                        .or_else(|| else_target.parse::<i64>().ok().and_then(|id| self.blocks.get(&id).copied()))
                };

                tracing::info!("lower_br: then_target={}, then_block={:?}, else_target={}, else_block={:?}", then_target, then_block, else_target, else_block);

                if let (Some(then), Some(else_)) = (then_block, else_block) {
                    tracing::info!("lower_br: emitting brif");
                    builder.ins().brif(cond_i64, then, &[], else_, &[]);
                } else {
                    tracing::warn!("lower_br: failed to resolve blocks, then={:?}, else={:?}", then_block, else_block);
                }
            } else {
                tracing::warn!("lower_br: cond_val not found for cond_id={}", instr.operands[0]);
            }
        } else {
            tracing::warn!("lower_br: not enough operands, len={}", instr.operands.len());
        }
        Ok(())
    }

    fn lower_instr(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        if let Some(ty) = &instr.r#type {
            self.value_types.insert(instr.id.clone(), ty.clone());
        }
        match instr.opcode.as_str() {
            "ret" => self.lower_ret(builder, instr),
            "jmp" => self.lower_jmp(builder, instr),
            "br" => self.lower_br(builder, instr),
            "literal" => self.lower_literal(builder, instr),
            "binary" => self.lower_binary(builder, instr),
            "call" => self.lower_call(builder, instr),
            "alloc" => self.lower_alloc(builder, instr),
            "store" => self.lower_store(builder, instr),
            "load" => self.lower_load(builder, instr),
            "ident" => self.lower_ident(builder, instr),
            "prop" => self.lower_prop(builder, instr),
            "elem" => self.lower_elem(builder, instr),
            "object" => self.lower_object(builder, instr),
            "array" => self.lower_array(builder, instr),
            "new" => self.lower_new(builder, instr),
            "throw" => self.lower_throw(builder, instr),
            "iter.keys" => self.lower_iter_keys(builder, instr),
            "iter.values" => self.lower_iter_values(builder, instr),
            "iter.async_values" => self.lower_iter_async_values(builder, instr),
            "iter.has_next" => self.lower_iter_has_next(builder, instr),
            "iter.next" => self.lower_iter_next(builder, instr),
            "try.begin" => self.lower_try_begin(builder, instr),
            "try.end" => self.lower_try_end(builder, instr),
            "catch.begin" => self.lower_catch_begin(builder, instr),
            "catch.end" => self.lower_catch_end(builder, instr),
            "finally.begin" => self.lower_finally_begin(builder, instr),
            "finally.end" => self.lower_finally_end(builder, instr),
            _ => {
                tracing::warn!("unhandled opcode: {}", instr.opcode);
                let ty = instr.r#type.as_deref().unwrap_or("i64");
                let cl_ty = map_type(ty).unwrap_or(types::I64);
                let placeholder = if cl_ty == types::F64 {
                    builder.ins().f64const(0.0)
                } else {
                    builder.ins().iconst(cl_ty, 0)
                };
                self.values.insert(instr.id.clone(), placeholder);
                Ok(())
            }
        }
    }

    fn lower_ident(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let name = instr.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");

        self.ident_names.insert(instr.id.clone(), name.to_string());

        for (module_name, specs) in self.imports.iter() {
            if specs.contains(&name.to_string()) {
                self.imported_idents
                    .insert(instr.id.clone(), module_name.clone());
                tracing::debug!("ident {} is imported from module {}", name, module_name);
                break;
            }
        }

        let ty_id = instr.r#type.as_deref().unwrap_or("i64");
        let ty_kind = self.types.get(ty_id).cloned().unwrap_or_default();
        let cl_ty = map_type(&ty_kind).unwrap_or(types::F64);
        
        let var_key = format!("var_{}", name);
        if let Some(&slot_ptr) = self.values.get(&var_key) {
            let val_type = self.value_types.get(&var_key).cloned().unwrap_or_default();
            let val_kind = self.types.get(&val_type).cloned().unwrap_or_default();
            let actual_kind = if val_kind.is_empty() { val_type.clone() } else { val_kind };
            let load_ty = if actual_kind == "number" || actual_kind == "literal" {
                types::F64
            } else {
                types::I64
            };
            let val = builder.ins().load(load_ty, cranelift::prelude::MemFlags::new(), slot_ptr, 0);
            self.values.insert(instr.id.clone(), val);
            tracing::info!("lower_ident: loaded var_key={}, val_type={}, actual_kind={}, load_ty={:?}", var_key, val_type, actual_kind, load_ty);
            self.value_types.insert(instr.id.clone(), val_type);
        } else {
            tracing::warn!("lower_ident: variable {} not found, using default value", var_key);
            let val = builder.ins().f64const(0.0);
            self.values.insert(instr.id.clone(), val);
            self.value_types.insert(instr.id.clone(), ty_id.to_string());
        }

        Ok(())
    }

    fn lower_prop(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let prop_name = instr.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");

        self.prop_names
            .insert(instr.id.clone(), prop_name.to_string());

        if let Some(base_id) = instr.operands.first() {
            self.prop_base_idents
                .insert(instr.id.clone(), base_id.clone());
        }

        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let val = if cl_ty == types::F64 {
            builder.ins().f64const(0.0)
        } else {
            builder.ins().iconst(cl_ty, 0)
        };

        self.values.insert(instr.id.clone(), val);
        tracing::debug!("prop: {} -> {:?}", prop_name, val);
        Ok(())
    }

    fn lower_ret(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        self.has_terminator = true;
        if instr.operands.is_empty() {
            builder.ins().return_(&[]);
        } else if let Some(val_id) = instr.operands.first() {
            if let Some(&val) = self.values.get(val_id) {
                builder.ins().return_(&[val]);
            }
        }
        Ok(())
    }

    fn lower_jmp(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        self.has_terminator = true;
        if let Some(target) = instr.operands.first() {
            tracing::info!("lower_jmp: instr.id={}, target={}", instr.id, target);
            if let Some(&target_block) = self.label_to_block.get(target) {
                tracing::info!("lower_jmp: jumping to block {:?} (from label {})", target_block, target);
                builder.ins().jump(target_block, &[]);
            } else if let Ok(target_id) = target.parse::<i64>() {
                if let Some(&target_block) = self.blocks.get(&target_id) {
                    tracing::info!("lower_jmp: jumping to block {:?} (from id {})", target_block, target_id);
                    builder.ins().jump(target_block, &[]);
                } else {
                    tracing::warn!("lower_jmp: target block not found for id {}", target_id);
                }
            } else {
                tracing::warn!("lower_jmp: could not resolve target {}", target);
            }
        } else {
            tracing::warn!("lower_jmp: no target operand");
        }
        Ok(())
    }

    fn lower_br(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        self.has_terminator = true;
        if instr.operands.len() >= 3 {
            if let Some(&cond_val) = self.values.get(&instr.operands[0]) {
                let cond_type_id = self.value_types.get(&instr.operands[0]).cloned().unwrap_or_default();
                let cond_kind = self.types.get(&cond_type_id).cloned().unwrap_or_default();
                
                tracing::info!("lower_br: cond_id={}, cond_type_id={}, cond_kind={}, instr.id={}", instr.operands[0], cond_type_id, cond_kind, instr.id);
                
                let cond_i64 = if cond_kind == "number" || cond_kind == "literal" {
                    builder.ins().fcvt_to_sint_sat(types::I64, cond_val)
                } else if cond_kind == "boolean" || cond_kind == "bool" {
                    cond_val
                } else if cond_kind.is_empty() {
                    builder.ins().fcvt_to_sint_sat(types::I64, cond_val)
                } else {
                    cond_val
                };
                
                let then_target = &instr.operands[1];
                let else_target = &instr.operands[2];

                let then_block = self.label_to_block.get(then_target)
                    .copied()
                    .or_else(|| then_target.parse::<i64>().ok().and_then(|id| self.blocks.get(&id).copied()));
                
                let else_block = self.label_to_block.get(else_target)
                    .copied()
                    .or_else(|| else_target.parse::<i64>().ok().and_then(|id| self.blocks.get(&id).copied()));

                tracing::info!("lower_br: then_target={}, then_block={:?}, else_target={}, else_block={:?}", then_target, then_block, else_target, else_block);

                if let (Some(then), Some(else_)) = (then_block, else_block) {
                    tracing::info!("lower_br: emitting brif");
                    builder.ins().brif(cond_i64, then, &[], else_, &[]);
                } else {
                    tracing::warn!("lower_br: failed to resolve blocks, then={:?}, else={:?}", then_block, else_block);
                }
            } else {
                tracing::warn!("lower_br: cond_val not found for cond_id={}", instr.operands[0]);
            }
        } else {
            tracing::warn!("lower_br: not enough operands, len={}", instr.operands.len());
        }
        Ok(())
    }

    fn lower_literal(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let ty_id = instr.r#type.as_deref().unwrap_or("i64");
        let ty_kind = self.types.get(ty_id).cloned().unwrap_or_default();
        tracing::info!("lower_literal: instr.id={}, ty_id={}, ty_kind={}, value={:?}", instr.id, ty_id, ty_kind, instr.value);
        tracing::info!("lower_literal: types map contains t6? {}, t6 value={:?}", self.types.contains_key("t6"), self.types.get("t6"));

        let val = if let Some(v) = &instr.value {
            match v {
                serde_json::Value::Number(n) => {
                    tracing::info!("lower_literal: value is Number: {:?}", n);
                    if ty_kind == "literal" || ty_kind == "number" {
                        if let Some(n) = n.as_f64() {
                            builder.ins().f64const(n)
                        } else if let Some(n) = n.as_i64() {
                            builder.ins().f64const(n as f64)
                        } else {
                            builder.ins().f64const(0.0)
                        }
                    } else {
                        let cl_ty = map_type(&ty_kind).unwrap_or(types::I64);
                        if let Some(n) = n.as_i64() {
                            builder.ins().iconst(cl_ty, n)
                        } else if let Some(n) = n.as_f64() {
                            builder.ins().f64const(n)
                        } else {
                            builder.ins().iconst(cl_ty, 0)
                        }
                    }
                }
                serde_json::Value::Bool(b) => {
                    tracing::info!("lower_literal: value is Bool: {}", b);
                    builder.ins().iconst(types::I8, if *b { 1 } else { 0 })
                }
                serde_json::Value::String(s) => {
                    tracing::info!("lower_literal: value is String: '{}', ty_kind={}", s, ty_kind);
                    if ty_kind == "literal" {
                        tracing::info!("lower_literal: ty_kind is literal, trying to parse '{}' as f64", s);
                        if let Ok(n) = s.parse::<f64>() {
                            tracing::info!("lower_literal: parsed string '{}' as f64: {}", s, n);
                            builder.ins().f64const(n)
                        } else {
                            tracing::info!("lower_literal: string '{}' is not a number, creating string struct", s);
                            let data_id = self.get_or_create_string_literal(s)?;
                            let global_value = self.module.declare_data_in_func(data_id, builder.func);
                            let ptr = builder.ins().global_value(types::I64, global_value);
                            let len = builder.ins().iconst(types::I64, s.len() as i64);

                            let slot =
                                builder.create_sized_stack_slot(cranelift::prelude::StackSlotData::new(
                                    cranelift::prelude::StackSlotKind::ExplicitSlot,
                                    16,
                                    0,
                                ));
                            let struct_ptr = builder.ins().stack_addr(types::I64, slot, 0);
                            builder.ins().store(
                                cranelift::prelude::MemFlags::trusted(),
                                ptr,
                                struct_ptr,
                                0,
                            );
                            builder.ins().store(
                                cranelift::prelude::MemFlags::trusted(),
                                len,
                                struct_ptr,
                                8,
                            );

                            struct_ptr
                        }
                    } else if ty_kind == "number" {
                        tracing::info!("lower_literal: ty_kind is number, trying to parse '{}' as f64", s);
                        if let Ok(n) = s.parse::<f64>() {
                            tracing::info!("lower_literal: parsed string '{}' as f64: {}", s, n);
                            builder.ins().f64const(n)
                        } else {
                            tracing::info!("lower_literal: string '{}' is not a number, returning 0.0", s);
                            builder.ins().f64const(0.0)
                        }
                    } else {
                        tracing::info!("lower_literal: ty_kind is {}, creating string struct", ty_kind);
                        let data_id = self.get_or_create_string_literal(s)?;
                        let global_value = self.module.declare_data_in_func(data_id, builder.func);
                        let ptr = builder.ins().global_value(types::I64, global_value);
                        let len = builder.ins().iconst(types::I64, s.len() as i64);

                        let slot =
                            builder.create_sized_stack_slot(cranelift::prelude::StackSlotData::new(
                                cranelift::prelude::StackSlotKind::ExplicitSlot,
                                16,
                                0,
                            ));
                        let struct_ptr = builder.ins().stack_addr(types::I64, slot, 0);
                        builder.ins().store(
                            cranelift::prelude::MemFlags::trusted(),
                            ptr,
                            struct_ptr,
                            0,
                        );
                        builder.ins().store(
                            cranelift::prelude::MemFlags::trusted(),
                            len,
                            struct_ptr,
                            8,
                        );

                        struct_ptr
                    }
                }
                serde_json::Value::Null => builder.ins().iconst(types::I64, 0),
                _ => builder.ins().iconst(types::I64, 0),
            }
        } else {
            builder.ins().iconst(types::I64, 0)
        };

        self.values.insert(instr.id.clone(), val);
        self.value_types.insert(instr.id.clone(), ty_id.to_string());
        tracing::info!("lower_literal: stored value for instr.id={}, ty_id={}", instr.id, ty_id);
        
        if let Some(v) = &instr.value {
            if let serde_json::Value::String(s) = v {
                self.literal_values.insert(instr.id.clone(), s.clone());
            } else if let serde_json::Value::Number(n) = v {
                self.literal_values.insert(instr.id.clone(), n.to_string());
            }
        }
        
        Ok(())
    }

    fn get_or_create_string_literal(&mut self, s: &str) -> Result<cranelift_module::DataId> {
        if let Some(&id) = self.string_literals.get(s) {
            return Ok(id);
        }

        let mut data = DataDescription::new();
        let bytes = s.as_bytes().to_vec();
        data.define(bytes.into_boxed_slice());

        let id = self.module.declare_data(
            &format!("str_{}", self.string_literals.len()),
            Linkage::Local,
            false,
            false,
        )?;

        self.module.define_data(id, &data)?;
        self.string_literals.insert(s.to_string(), id);

        Ok(id)
    }

    fn lower_binary(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        if instr.operands.len() < 2 {
            return Ok(());
        }

        let left_id = &instr.operands[0];
        let right_id = &instr.operands[1];

        if let (Some(&left), Some(&right)) = (self.values.get(left_id), self.values.get(right_id)) {
            let op = instr.value.as_ref().and_then(|v| v.as_str()).unwrap_or("+");
            
            let left_type_id = self.value_types.get(left_id).cloned().unwrap_or_default();
            let left_kind = self.types.get(&left_type_id).cloned().unwrap_or_default();
            let right_type_id = self.value_types.get(right_id).cloned().unwrap_or_default();
            let right_kind = self.types.get(&right_type_id).cloned().unwrap_or_default();
            
            let left_is_float = left_kind == "number" || left_kind == "literal";
            let right_is_float = right_kind == "number" || right_kind == "literal";
            let is_float = left_is_float || right_is_float;
            
            tracing::info!("lower_binary: instr.id={}, op={}, left_id={}, left_type_id={}, left_kind={}, right_id={}, right_type_id={}, right_kind={}, is_float={}", instr.id, op, left_id, left_type_id, left_kind, right_id, right_type_id, right_kind, is_float);
            
            let (left_val, right_val) = if left_is_float && !right_is_float {
                let right_f64 = builder.ins().fcvt_from_sint(types::F64, right);
                (left, right_f64)
            } else if !left_is_float && right_is_float {
                let left_f64 = builder.ins().fcvt_from_sint(types::F64, left);
                (left_f64, right)
            } else {
                (left, right)
            };

            let result = match op {
                "+" | "KindPlusToken" => {
                    if is_float {
                        builder.ins().fadd(left_val, right_val)
                    } else {
                        builder.ins().iadd(left_val, right_val)
                    }
                }
                "-" | "KindMinusToken" => {
                    if is_float {
                        builder.ins().fsub(left_val, right_val)
                    } else {
                        builder.ins().isub(left_val, right_val)
                    }
                }
                "*" | "KindAsteriskToken" => {
                    if is_float {
                        builder.ins().fmul(left_val, right_val)
                    } else {
                        builder.ins().imul(left_val, right_val)
                    }
                }
                "/" | "KindSlashToken" => {
                    if is_float {
                        builder.ins().fdiv(left_val, right_val)
                    } else {
                        builder.ins().sdiv(left_val, right_val)
                    }
                }
                "%" | "KindPercentToken" => {
                    if is_float {
                        builder.ins().fdiv(left_val, right_val)
                    } else {
                        builder.ins().srem(left_val, right_val)
                    }
                }
                "==" | "KindEqualsEqualsToken" => {
                    let cmp = if is_float {
                        builder.ins().fcmp(FloatCC::Equal, left_val, right_val)
                    } else {
                        builder.ins().icmp(IntCC::Equal, left_val, right_val)
                    };
                    builder.ins().uextend(types::I64, cmp)
                }
                "!=" | "KindExclamationEqualsToken" | "KindExclamationEqualsEqualsToken" => {
                    let cmp = if is_float {
                        builder.ins().fcmp(FloatCC::NotEqual, left_val, right_val)
                    } else {
                        builder.ins().icmp(IntCC::NotEqual, left_val, right_val)
                    };
                    builder.ins().uextend(types::I64, cmp)
                }
                "<" | "KindLessThanToken" => {
                    let cmp = if is_float {
                        builder.ins().fcmp(FloatCC::LessThan, left_val, right_val)
                    } else {
                        builder.ins().icmp(IntCC::SignedLessThan, left_val, right_val)
                    };
                    builder.ins().uextend(types::I64, cmp)
                }
                "<=" | "KindLessThanEqualsToken" => {
                    let cmp = if is_float {
                        builder.ins().fcmp(FloatCC::LessThanOrEqual, left_val, right_val)
                    } else {
                        builder.ins().icmp(IntCC::SignedLessThanOrEqual, left_val, right_val)
                    };
                    builder.ins().uextend(types::I64, cmp)
                }
                ">" | "KindGreaterThanToken" => {
                    let cmp = if is_float {
                        builder.ins().fcmp(FloatCC::GreaterThan, left_val, right_val)
                    } else {
                        builder.ins().icmp(IntCC::SignedGreaterThan, left_val, right_val)
                    };
                    builder.ins().uextend(types::I64, cmp)
                }
                ">=" | "KindGreaterThanEqualsToken" => {
                    let cmp = if is_float {
                        builder.ins().fcmp(FloatCC::GreaterThanOrEqual, left_val, right_val)
                    } else {
                        builder.ins().icmp(IntCC::SignedGreaterThanOrEqual, left_val, right_val)
                    };
                    builder.ins().uextend(types::I64, cmp)
                }
                "&&" | "KindAmpersandAmpersandToken" => builder.ins().band(left_val, right_val),
                "||" | "KindBarBarToken" => builder.ins().bor(left_val, right_val),
                _ => {
                    tracing::warn!("unhandled binary op: {}", op);
                    left
                }
            };

            self.values.insert(instr.id.clone(), result);
            let ty_id = instr.r#type.as_deref().unwrap_or("i64");
            self.value_types.insert(instr.id.clone(), ty_id.to_string());
        }

        Ok(())
    }

    fn lower_call(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        if instr.operands.is_empty() {
            return Ok(());
        }

        let callee_id = &instr.operands[0];
        tracing::debug!("lower_call: callee_id={}", callee_id);

        let base_ident_id = if self.ident_names.contains_key(callee_id) {
            callee_id.clone()
        } else if self.prop_names.contains_key(callee_id) {
            self.prop_base_idents
                .get(callee_id)
                .cloned()
                .unwrap_or_else(|| callee_id.clone())
        } else {
            callee_id.clone()
        };

        tracing::debug!("lower_call: base_ident_id={}", base_ident_id);

        if let Some(func_name) = self.ident_names.get(&base_ident_id).cloned() {
            if let Some(&func_id) = self.local_funcs.get(&func_name) {
                tracing::info!("resolved local function call: {}", func_name);
                self.emit_local_call(builder, func_id, &instr.operands[1..])?;
                
                let ty = instr.r#type.as_deref().unwrap_or("i64");
                let cl_ty = map_type(ty).unwrap_or(types::I64);
                let result = if cl_ty == types::F64 {
                    builder.ins().f64const(0.0)
                } else {
                    builder.ins().iconst(cl_ty, 0)
                };
                self.values.insert(instr.id.clone(), result);
                return Ok(());
            }
        }

        if let Some(module_name) = self.imported_idents.get(&base_ident_id) {
            if let Some(ident_name) = self.ident_names.get(&base_ident_id).cloned() {
                let prop_name = self.prop_names.get(callee_id).cloned();

                let path: Vec<String> = if let Some(p) = prop_name {
                    vec![ident_name.clone(), p]
                } else {
                    vec![ident_name.clone()]
                };

                tracing::debug!("lower_call: resolving {:?} from {}", path, module_name);

                let path_refs: Vec<&str> = path.iter().map(|s| s.as_str()).collect();
                if let Some(symbol_name) =
                    self.module_registry.resolve_symbol(module_name, &path_refs)
                {
                    tracing::info!(
                        "resolved call {} -> {} from module {}",
                        path.join("."),
                        symbol_name,
                        module_name
                    );
                    self.emit_extern_call(builder, &symbol_name, &instr.operands[1..], &instr.id)?;
                    return Ok(());
                } else {
                    tracing::warn!(
                        "could not resolve symbol {:?} in module {}",
                        path,
                        module_name
                    );
                }
            }
        } else {
            tracing::warn!("no module found for ident_id={}", base_ident_id);
        }

        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let result = if cl_ty == types::F64 {
            builder.ins().f64const(0.0)
        } else {
            builder.ins().iconst(cl_ty, 0)
        };
        self.values.insert(instr.id.clone(), result);

        Ok(())
    }

    fn emit_local_call(
        &mut self,
        builder: &mut FunctionBuilder,
        func_id: cranelift_module::FuncId,
        _args: &[String],
    ) -> Result<()> {
        let func_ref = self.module.declare_func_in_func(func_id, builder.func);
        builder.ins().call(func_ref, &[]);
        tracing::debug!("called local function");
        Ok(())
    }

    fn emit_extern_call(
        &mut self,
        builder: &mut FunctionBuilder,
        symbol_name: &str,
        args: &[String],
        result_id: &str,
    ) -> Result<()> {
        let mut actual_symbol = symbol_name.to_string();
        
        if args.len() == 1 {
            if let Some(arg_id) = args.first() {
                let arg_type_id = self.value_types.get(arg_id).cloned().unwrap_or_else(|| "i64".to_string());
                let arg_type_kind = self.types.get(&arg_type_id).cloned().unwrap_or_default();
                let actual_kind = if arg_type_kind.is_empty() { arg_type_id.clone() } else { arg_type_kind };
                
                let is_numeric = if actual_kind == "number" {
                    true
                } else if actual_kind == "literal" {
                    if let Some(literal_value) = self.literal_values.get(arg_id) {
                        literal_value.parse::<f64>().is_ok()
                    } else {
                        false
                    }
                } else {
                    false
                };
                
                tracing::info!("emit_extern_call: arg_id={}, arg_type_id={}, actual_kind={}, is_numeric={}", arg_id, arg_type_id, actual_kind, is_numeric);
                
                if is_numeric && symbol_name == "wolstn_std_console_log" {
                    actual_symbol = "wolstn_std_console_log_num".to_string();
                }
            }
        }
        
        let func_id = self.get_or_declare_extern_func(&actual_symbol)?;

        let mut arg_values = Vec::new();
        for (idx, arg_id) in args.iter().enumerate() {
            tracing::info!("emit_extern_call: looking up arg_id={}", arg_id);
            if let Some(&arg_val) = self.values.get(arg_id) {
                tracing::info!("emit_extern_call: found arg_val for arg_id={}", arg_id);
                let arg_type_id = self.value_types.get(arg_id).cloned().unwrap_or_else(|| "i64".to_string());
                let arg_type_kind = self.types.get(&arg_type_id).cloned().unwrap_or_default();
                let actual_kind = if arg_type_kind.is_empty() { arg_type_id.clone() } else { arg_type_kind };
                
                let is_string_literal = if actual_kind == "literal" {
                    if let Some(literal_value) = self.literal_values.get(arg_id) {
                        literal_value.parse::<f64>().is_err()
                    } else {
                        false
                    }
                } else {
                    false
                };
                
                tracing::info!("emit_extern_call arg: arg_id={}, arg_type_id={}, actual_kind={}, is_string_literal={}", arg_id, arg_type_id, actual_kind, is_string_literal);
                
                if actual_kind == "string" || actual_kind == "object" || actual_kind == "array" || is_string_literal {
                    let ptr = builder.ins().load(
                        types::I64,
                        cranelift::prelude::MemFlags::trusted(),
                        arg_val,
                        0,
                    );
                    let len = builder.ins().load(
                        types::I64,
                        cranelift::prelude::MemFlags::trusted(),
                        arg_val,
                        8,
                    );
                    arg_values.push(ptr);
                    arg_values.push(len);
                } else if actual_symbol == "wolstn_std_math_random_int" {
                    tracing::info!("emit_extern_call: Math.randomInt arg, actual_kind={}, converting to i64", actual_kind);
                    let i64_val = if actual_kind == "number" || actual_kind == "literal" {
                        tracing::info!("emit_extern_call: converting f64 to i64 for arg_id={}", arg_id);
                        builder.ins().fcvt_to_sint_sat(types::I64, arg_val)
                    } else {
                        arg_val
                    };
                    arg_values.push(i64_val);
                    tracing::info!("emit_extern_call: pushed i64 arg, arg_values.len()={}", arg_values.len());
                } else {
                    arg_values.push(arg_val);
                }
            }
        }

        let func_ref = self.module.declare_func_in_func(func_id, builder.func);
        tracing::info!("emit_extern_call: calling {} with {} args", actual_symbol, arg_values.len());
        let call = builder.ins().call(func_ref, &arg_values);
        
        if actual_symbol == "wolstn_std_math_random" || actual_symbol == "wolstn_std_stdio_read_number" {
            let result = builder.inst_results(call)[0];
            self.values.insert(result_id.to_string(), result);
            self.value_types.insert(result_id.to_string(), "f64".to_string());
        } else if actual_symbol == "wolstn_std_math_random_int" {
            let i64_result = builder.inst_results(call)[0];
            let f64_result = builder.ins().fcvt_from_sint(types::F64, i64_result);
            self.values.insert(result_id.to_string(), f64_result);
            self.value_types.insert(result_id.to_string(), "f64".to_string());
        }
        
        tracing::debug!("called extern function: {}", actual_symbol);

        Ok(())
    }

    fn get_or_declare_extern_func(&mut self, symbol_name: &str) -> Result<FuncId> {
        if let Some(&id) = self.extern_funcs.get(symbol_name) {
            return Ok(id);
        }

        let sig = self.get_extern_func_signature(symbol_name);

        let id = self
            .module
            .declare_function(symbol_name, Linkage::Import, &sig)?;
        self.extern_funcs.insert(symbol_name.to_string(), id);

        Ok(id)
    }
    
    fn get_extern_func_signature(&self, symbol_name: &str) -> cranelift::prelude::Signature {
        let mut sig = self.module.make_signature();
        
        match symbol_name {
            "wolstn_std_console_log" | "wolstn_std_console_error" => {
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
            }
            "wolstn_std_console_log_num" => {
                sig.params.push(cranelift::prelude::AbiParam::new(types::F64));
            }
            "wolstn_std_math_random" => {
                sig.returns.push(cranelift::prelude::AbiParam::new(types::F64));
            }
            "wolstn_std_math_random_int" => {
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::I64));
            }
            "wolstn_std_math_floor" | "wolstn_std_math_ceil" | "wolstn_std_math_round" | 
            "wolstn_std_math_abs" | "wolstn_std_math_sqrt" => {
                sig.params.push(cranelift::prelude::AbiParam::new(types::F64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::F64));
            }
            "wolstn_std_math_min" | "wolstn_std_math_max" | "wolstn_std_math_pow" => {
                sig.params.push(cranelift::prelude::AbiParam::new(types::F64));
                sig.params.push(cranelift::prelude::AbiParam::new(types::F64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::F64));
            }
            "wolstn_std_stdio_read_number" => {
                sig.returns.push(cranelift::prelude::AbiParam::new(types::F64));
            }
            "wolstn_std_stdio_write" | "wolstn_std_stdio_write_line" => {
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::I64));
            }
            _ => {
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
            }
        }
        
        sig
    }

    fn lower_alloc(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let ty_id = instr.r#type.as_deref().unwrap_or("i64");
        let ty_kind = self.types.get(ty_id).cloned().unwrap_or_default();
        let cl_ty = map_type(&ty_kind).unwrap_or(types::F64);

        let slot = builder.create_sized_stack_slot(cranelift::prelude::StackSlotData::new(
            cranelift::prelude::StackSlotKind::ExplicitSlot,
            cl_ty.bytes(),
            0,
        ));

        let ptr = builder.ins().stack_addr(types::I64, slot, 0);
        self.values.insert(instr.id.clone(), ptr);
        self.value_types.insert(instr.id.clone(), ty_id.to_string());
        
        if let Some(var_name) = instr.value.as_ref().and_then(|v| v.as_str()) {
            let var_key = format!("var_{}", var_name);
            self.values.insert(var_key.clone(), ptr);
            self.value_types.insert(var_key.clone(), ty_id.to_string());
            tracing::info!("lower_alloc: created var_key={} with ptr, ty_kind={}, cl_ty={:?}", var_key, ty_kind, cl_ty);
        }

        Ok(())
    }

    fn lower_store(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        if instr.operands.is_empty() {
            return Ok(());
        }

        let (val_id, var_name, var_type_from_ident) = if instr.operands.len() >= 2 {
            let var_id = &instr.operands[0];
            let val_id = &instr.operands[1];
            let var_name = self.ident_names.get(var_id).cloned();
            let var_type_from_ident = self.value_types.get(var_id).cloned();
            (val_id, var_name, var_type_from_ident)
        } else {
            let val_id = &instr.operands[0];
            let var_name = instr.value.as_ref().and_then(|v| v.as_str()).map(|s| s.to_string());
            (val_id, var_name, None)
        };

        let var_type_id = var_type_from_ident.as_deref().unwrap_or_else(|| instr.r#type.as_deref().unwrap_or(""));
        let var_type_kind = self.types.get(var_type_id).cloned().unwrap_or_default();
        let var_is_number = var_type_kind == "number";

        if let Some(&val) = self.values.get(val_id) {
            let val_type_id = self.value_types.get(val_id).cloned().unwrap_or_default();
            let val_kind = self.types.get(&val_type_id).cloned().unwrap_or_default();
            let actual_kind = if val_kind.is_empty() { val_type_id.clone() } else { val_kind };
            let val_is_i64 = val_type_id == "i64";
            let val_is_f64 = val_type_id == "f64";
            
            if let Some(var_name) = var_name {
                let var_key = format!("var_{}", var_name);
                
                let slot_ptr = if let Some(&ptr) = self.values.get(&var_key) {
                    ptr
                } else {
                    let store_ty = if var_is_number || actual_kind == "number" || actual_kind == "literal" {
                        types::F64
                    } else if actual_kind == "array" || actual_kind == "object" {
                        types::I64
                    } else {
                        types::I64
                    };
                    
                    let slot = builder.create_sized_stack_slot(cranelift::prelude::StackSlotData::new(
                        cranelift::prelude::StackSlotKind::ExplicitSlot,
                        if store_ty == types::F64 { 8 } else { 16 },
                        0,
                    ));
                    let ptr = builder.ins().stack_addr(types::I64, slot, 0);
                    self.values.insert(var_key.clone(), ptr);
                    self.value_types.insert(var_key.clone(), var_type_id.to_string());
                    tracing::info!("lower_store: created var_key={} with ptr, var_is_number={}, actual_kind={}", var_key, var_is_number, actual_kind);
                    ptr
                };
                
                let final_val = if var_is_number && val_is_i64 {
                    tracing::info!("lower_store: converting i64 to f64 for var_key={}", var_key);
                    builder.ins().fcvt_from_sint(types::F64, val)
                } else {
                    val
                };
                
                let store_ty = if var_is_number || actual_kind == "number" || actual_kind == "literal" || val_is_f64 {
                    types::F64
                } else {
                    types::I64
                };
                builder.ins().store(cranelift::prelude::MemFlags::new(), final_val, slot_ptr, 0);
                self.value_types.insert(var_key.clone(), var_type_id.to_string());
                tracing::info!("lower_store: stored value {} (type_id={}, kind={}) to var_key={}, store_ty={:?}", val_id, val_type_id, actual_kind, var_key, store_ty);
            }
            
            self.values.insert(instr.id.clone(), val);
            if !self.value_types.contains_key(&instr.id) {
                self.value_types.insert(instr.id.clone(), val_type_id.clone());
            }
            
            if let Some(literal_val) = self.literal_values.get(val_id).cloned() {
                self.literal_values.insert(instr.id.clone(), literal_val);
            }
        }

        Ok(())
    }

    fn lower_load(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }

    fn lower_elem(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let ty_id = instr.r#type.as_deref().unwrap_or("i64");
        let ty_kind = self.types.get(ty_id).cloned().unwrap_or_default();
        let cl_ty = map_type(&ty_kind).unwrap_or(types::F64);
        
        if instr.operands.len() >= 2 {
            let arr_id = &instr.operands[0];
            let idx_id = &instr.operands[1];
            if let (Some(&arr_ptr), Some(&idx_val)) = (self.values.get(arr_id), self.values.get(idx_id)) {
                let idx_ty = self.value_types.get(idx_id).cloned().unwrap_or_default();
                let idx_kind = self.types.get(&idx_ty).cloned().unwrap_or_default();
                
                let idx_i64 = if idx_kind == "literal" || idx_kind == "number" {
                    builder.ins().fcvt_to_sint_sat(types::I64, idx_val)
                } else {
                    idx_val
                };
                
                let offset = builder.ins().imul_imm(idx_i64, 8);
                let elem_offset = builder.ins().iadd_imm(offset, 16);
                let elem_addr = builder.ins().iadd(arr_ptr, elem_offset);
                let val = builder.ins().load(cl_ty, cranelift::prelude::MemFlags::new(), elem_addr, 0);
                self.values.insert(instr.id.clone(), val);
                self.value_types.insert(instr.id.clone(), ty_id.to_string());
                return Ok(());
            }
        }
        
        let val = builder.ins().f64const(0.0);
        self.values.insert(instr.id.clone(), val);
        Ok(())
    }

    fn lower_object(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let slot = builder.create_sized_stack_slot(cranelift::prelude::StackSlotData::new(
            cranelift::prelude::StackSlotKind::ExplicitSlot,
            16,
            0,
        ));
        let ptr = builder.ins().stack_addr(types::I64, slot, 0);
        self.values.insert(instr.id.clone(), ptr);
        Ok(())
    }

    fn lower_array(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let elem_count = instr.operands.len().max(1);
        let slot = builder.create_sized_stack_slot(cranelift::prelude::StackSlotData::new(
            cranelift::prelude::StackSlotKind::ExplicitSlot,
            (16 + elem_count * 8) as u32,
            0,
        ));
        let ptr = builder.ins().stack_addr(types::I64, slot, 0);
        
        let len_ptr = builder.ins().iadd_imm(ptr, 0);
        let len_val = builder.ins().iconst(types::I64, elem_count as i64);
        builder.ins().store(cranelift::prelude::MemFlags::new(), len_val, len_ptr, 0);
        
        for (i, elem_id) in instr.operands.iter().enumerate() {
            if let Some(&elem_val) = self.values.get(elem_id) {
                let offset = 16 + (i as i32 * 8);
                let elem_addr = builder.ins().iadd_imm(ptr, offset as i64);
                let elem_type_id = self.value_types.get(elem_id).cloned().unwrap_or_default();
                let elem_type_kind = self.types.get(&elem_type_id).cloned().unwrap_or_default();
                tracing::info!("lower_array: elem_id={}, elem_type_kind={}, offset={}", elem_id, elem_type_kind, offset);
                builder.ins().store(cranelift::prelude::MemFlags::new(), elem_val, elem_addr, 0);
            } else {
                tracing::warn!("lower_array: no value for elem_id={}", elem_id);
            }
        }
        
        self.values.insert(instr.id.clone(), ptr);
        Ok(())
    }

    fn lower_new(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let val = if cl_ty == types::F64 {
            builder.ins().f64const(0.0)
        } else {
            builder.ins().iconst(cl_ty, 0)
        };
        self.values.insert(instr.id.clone(), val);
        Ok(())
    }

    fn lower_throw(&mut self, builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        self.has_terminator = true;
        builder.ins().trap(cranelift::prelude::TrapCode::user(1).unwrap());
        Ok(())
    }

    fn lower_iter_keys(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let func_id = self.get_or_declare_iter_func("wolstn_rt_iter_keys")?;
        
        let mut args = Vec::new();
        if let Some(obj_id) = instr.operands.first() {
            if let Some(&obj_ptr) = self.values.get(obj_id) {
                args.push(obj_ptr);
                let len = builder.ins().iconst(types::I64, 0);
                args.push(len);
            }
        }
        
        if args.is_empty() {
            args.push(builder.ins().iconst(types::I64, 0));
            args.push(builder.ins().iconst(types::I64, 0));
        }
        
        let func_ref = self.module.declare_func_in_func(func_id, builder.func);
        let call = builder.ins().call(func_ref, &args);
        let iter_ptr = builder.inst_results(call)[0];
        
        self.values.insert(instr.id.clone(), iter_ptr);
        Ok(())
    }

    fn lower_iter_values(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let func_id = self.get_or_declare_iter_func("wolstn_rt_iter_values")?;
        
        let mut args = Vec::new();
        if let Some(obj_id) = instr.operands.first() {
            if let Some(&obj_ptr) = self.values.get(obj_id) {
                let len = builder.ins().load(
                    types::I64,
                    cranelift::prelude::MemFlags::trusted(),
                    obj_ptr,
                    0,
                );
                args.push(obj_ptr);
                args.push(len);
            }
        }
        
        if args.is_empty() {
            args.push(builder.ins().iconst(types::I64, 0));
            args.push(builder.ins().iconst(types::I64, 0));
        }
        
        let func_ref = self.module.declare_func_in_func(func_id, builder.func);
        let call = builder.ins().call(func_ref, &args);
        let iter_ptr = builder.inst_results(call)[0];
        
        self.values.insert(instr.id.clone(), iter_ptr);
        Ok(())
    }

    fn lower_iter_async_values(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let slot = builder.create_sized_stack_slot(cranelift::prelude::StackSlotData::new(
            cranelift::prelude::StackSlotKind::ExplicitSlot,
            32,
            0,
        ));
        let ptr = builder.ins().stack_addr(types::I64, slot, 0);
        self.values.insert(instr.id.clone(), ptr);
        Ok(())
    }

    fn lower_iter_has_next(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let func_id = self.get_or_declare_iter_func("wolstn_rt_iter_has_next")?;
        
        let mut args = Vec::new();
        if let Some(iter_id) = instr.operands.first() {
            if let Some(&iter_ptr) = self.values.get(iter_id) {
                args.push(iter_ptr);
            }
        }
        
        if args.is_empty() {
            args.push(builder.ins().iconst(types::I64, 0));
        }
        
        let func_ref = self.module.declare_func_in_func(func_id, builder.func);
        let call = builder.ins().call(func_ref, &args);
        let has_next = builder.inst_results(call)[0];
        
        self.values.insert(instr.id.clone(), has_next);
        Ok(())
    }

    fn lower_iter_next(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let func_id = self.get_or_declare_iter_func("wolstn_rt_iter_next")?;
        
        let mut args = Vec::new();
        if let Some(iter_id) = instr.operands.first() {
            if let Some(&iter_ptr) = self.values.get(iter_id) {
                args.push(iter_ptr);
            }
        }
        
        if args.is_empty() {
            args.push(builder.ins().iconst(types::I64, 0));
        }
        
        let func_ref = self.module.declare_func_in_func(func_id, builder.func);
        let call = builder.ins().call(func_ref, &args);
        let value = builder.inst_results(call)[0];
        
        self.values.insert(instr.id.clone(), value);
        self.value_types.insert(instr.id.clone(), "number".to_string());
        Ok(())
    }
    
    fn get_or_declare_iter_func(&mut self, name: &str) -> Result<FuncId> {
        if let Some(&id) = self.extern_funcs.get(name) {
            return Ok(id);
        }

        let sig = match name {
            "wolstn_rt_iter_keys" | "wolstn_rt_iter_values" => {
                let mut sig = self.module.make_signature();
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::I64));
                sig
            }
            "wolstn_rt_iter_has_next" => {
                let mut sig = self.module.make_signature();
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::I64));
                sig
            }
            "wolstn_rt_iter_next" => {
                let mut sig = self.module.make_signature();
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::F64));
                sig
            }
            _ => {
                let mut sig = self.module.make_signature();
                sig.params.push(cranelift::prelude::AbiParam::new(types::I64));
                sig.returns.push(cranelift::prelude::AbiParam::new(types::I64));
                sig
            }
        };

        let id = self.module.declare_function(name, Linkage::Import, &sig)?;
        self.extern_funcs.insert(name.to_string(), id);
        Ok(id)
    }

    fn lower_try_begin(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }

    fn lower_try_end(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }

    fn lower_catch_begin(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }

    fn lower_catch_end(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }

    fn lower_finally_begin(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }

    fn lower_finally_end(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }
}
