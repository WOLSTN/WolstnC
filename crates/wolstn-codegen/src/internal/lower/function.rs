use anyhow::Result;
use cranelift::prelude::{
    types, Block, FunctionBuilder, InstBuilder, IntCC, Value,
};
use cranelift_module::{Module, DataDescription, Linkage};
use cranelift_object::ObjectModule;
use std::collections::{HashMap, HashSet};
use wolstn_ir::{BasicBlock, Function as IrFunction, Instr};

use crate::internal::backend::types::map_type;
use crate::internal::core::codegen_::StdDecls;

pub struct FunctionLowerer<'a> {
    module: &'a mut ObjectModule,
    std_decls: &'a StdDecls,
    string_literals: &'a mut HashMap<String, cranelift_module::DataId>,
    wolstn_imports: &'a HashSet<String>,
    blocks: HashMap<i64, Block>,
    values: HashMap<String, Value>,
    prop_names: HashMap<String, String>,
    ident_names: HashMap<String, String>,
    stdlib_props: HashSet<String>,
    has_terminator: bool,
}

impl<'a> FunctionLowerer<'a> {
    pub fn new(
        module: &'a mut ObjectModule,
        std_decls: &'a StdDecls,
        string_literals: &'a mut HashMap<String, cranelift_module::DataId>,
        wolstn_imports: &'a HashSet<String>,
    ) -> Self {
        Self {
            module,
            std_decls,
            string_literals,
            wolstn_imports,
            blocks: HashMap::new(),
            values: HashMap::new(),
            prop_names: HashMap::new(),
            ident_names: HashMap::new(),
            stdlib_props: HashSet::new(),
            has_terminator: false,
        }
    }

    pub fn lower(&mut self, builder: &mut FunctionBuilder, func: &IrFunction) -> Result<()> {
        if let Some(body) = &func.body {
            for bb in &body.blocks {
                self.has_terminator = false;
                self.lower_block(builder, bb)?;
            }
        }
        Ok(())
    }

    fn lower_block(&mut self, builder: &mut FunctionBuilder, bb: &BasicBlock) -> Result<()> {
        let block = builder.create_block();
        self.blocks.insert(bb.id, block);
        
        builder.switch_to_block(block);
        builder.seal_block(block);
        
        for instr in &bb.instrs {
            self.lower_instr(builder, instr)?;
        }
        
        if !self.has_terminator {
            builder.ins().return_(&[]);
        }
        
        Ok(())
    }

    fn lower_instr(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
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
            _ => {
                tracing::warn!("unhandled opcode: {}", instr.opcode);
                let ty = instr.r#type.as_deref().unwrap_or("i64");
                let cl_ty = map_type(ty).unwrap_or(types::I64);
                let placeholder = builder.ins().iconst(cl_ty, 0);
                self.values.insert(instr.id.clone(), placeholder);
                Ok(())
            }
        }
    }

    fn lower_ident(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let name = instr.value.as_ref()
            .and_then(|v| v.as_str())
            .unwrap_or("");
        
        self.ident_names.insert(instr.id.clone(), name.to_string());
        
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let val = builder.ins().iconst(cl_ty, 0);
        
        self.values.insert(instr.id.clone(), val);
        tracing::debug!("ident: {} -> {:?}", name, val);
        Ok(())
    }

    fn lower_prop(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let prop_name = instr.value.as_ref()
            .and_then(|v| v.as_str())
            .unwrap_or("");
        
        self.prop_names.insert(instr.id.clone(), prop_name.to_string());
        
        if let Some(obj_id) = instr.operands.first() {
            if let Some(ident_name) = self.ident_names.get(obj_id) {
                if self.wolstn_imports.contains(ident_name) {
                    self.stdlib_props.insert(instr.id.clone());
                    tracing::debug!("prop {} is from wolstn import: {}", instr.id, ident_name);
                }
            }
        }
        
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let val = builder.ins().iconst(cl_ty, 0);
        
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
        if let Some(target_label) = instr.operands.first() {
            if let Ok(target_id) = target_label.parse::<i64>() {
                if let Some(&target_block) = self.blocks.get(&target_id) {
                    builder.ins().jump(target_block, &[]);
                }
            }
        }
        Ok(())
    }

    fn lower_br(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        self.has_terminator = true;
        if instr.operands.len() >= 3 {
            if let Some(&cond_val) = self.values.get(&instr.operands[0]) {
                let then_id: i64 = instr.operands[1].parse()?;
                let else_id: i64 = instr.operands[2].parse()?;
                
                if let (Some(&then_block), Some(&else_block)) = 
                    (self.blocks.get(&then_id), self.blocks.get(&else_id)) {
                    builder.ins().brif(cond_val, then_block, &[], else_block, &[]);
                }
            }
        }
        Ok(())
    }

    fn lower_literal(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        
        let val = if let Some(v) = &instr.value {
            match v {
                serde_json::Value::Number(n) => {
                    if let Some(n) = n.as_i64() {
                        builder.ins().iconst(cl_ty, n)
                    } else if let Some(n) = n.as_f64() {
                        builder.ins().f64const(n)
                    } else {
                        builder.ins().iconst(cl_ty, 0)
                    }
                }
                serde_json::Value::Bool(b) => {
                    builder.ins().iconst(types::I8, if *b { 1 } else { 0 })
                }
                serde_json::Value::String(s) => {
                    let data_id = self.get_or_create_string_literal(s)?;
                    let global_value = self.module.declare_data_in_func(data_id, builder.func);
                    let ptr = builder.ins().global_value(types::I64, global_value);
                    let len = builder.ins().iconst(types::I64, s.len() as i64);
                    
                    let slot = builder.create_sized_stack_slot(
                        cranelift::prelude::StackSlotData::new(
                            cranelift::prelude::StackSlotKind::ExplicitSlot,
                            16,
                            0,
                        ),
                    );
                    let struct_ptr = builder.ins().stack_addr(types::I64, slot, 0);
                    builder.ins().store(cranelift::prelude::MemFlags::trusted(), ptr, struct_ptr, 0);
                    builder.ins().store(cranelift::prelude::MemFlags::trusted(), len, struct_ptr, 8);
                    
                    struct_ptr
                }
                serde_json::Value::Null => {
                    builder.ins().iconst(cl_ty, 0)
                }
                _ => builder.ins().iconst(cl_ty, 0),
            }
        } else {
            builder.ins().iconst(cl_ty, 0)
        };
        
        self.values.insert(instr.id.clone(), val);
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
        
        if let (Some(&left), Some(&right)) = 
            (self.values.get(left_id), self.values.get(right_id)) {
            
            let op = instr.value.as_ref()
                .and_then(|v| v.as_str())
                .unwrap_or("+");
            
            let result = match op {
                "+" => builder.ins().iadd(left, right),
                "-" => builder.ins().isub(left, right),
                "*" => builder.ins().imul(left, right),
                "/" => builder.ins().sdiv(left, right),
                "%" => builder.ins().srem(left, right),
                "==" => {
                    let cmp = builder.ins().icmp(IntCC::Equal, left, right);
                    builder.ins().uextend(types::I64, cmp)
                }
                "!=" => {
                    let cmp = builder.ins().icmp(IntCC::NotEqual, left, right);
                    builder.ins().uextend(types::I64, cmp)
                }
                "<" => {
                    let cmp = builder.ins().icmp(IntCC::SignedLessThan, left, right);
                    builder.ins().uextend(types::I64, cmp)
                }
                "<=" => {
                    let cmp = builder.ins().icmp(IntCC::SignedLessThanOrEqual, left, right);
                    builder.ins().uextend(types::I64, cmp)
                }
                ">" => {
                    let cmp = builder.ins().icmp(IntCC::SignedGreaterThan, left, right);
                    builder.ins().uextend(types::I64, cmp)
                }
                ">=" => {
                    let cmp = builder.ins().icmp(IntCC::SignedGreaterThanOrEqual, left, right);
                    builder.ins().uextend(types::I64, cmp)
                }
                "&&" => {
                    builder.ins().band(left, right)
                }
                "||" => {
                    builder.ins().bor(left, right)
                }
                _ => {
                    tracing::warn!("unhandled binary op: {}", op);
                    left
                }
            };
            
            self.values.insert(instr.id.clone(), result);
        }
        
        Ok(())
    }

    fn lower_call(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        if instr.operands.is_empty() {
            return Ok(());
        }

        let callee_id = &instr.operands[0];
        
        if self.stdlib_props.contains(callee_id) {
            if let Some(prop_name) = self.prop_names.get(callee_id) {
                match prop_name.as_str() {
                    "log" => {
                        if instr.operands.len() > 1 {
                            if let Some(console_log_id) = self.std_decls.console_log {
                                let arg_id = &instr.operands[1];
                                if let Some(&arg_ptr) = self.values.get(arg_id) {
                                    let ptr = builder.ins().load(
                                        types::I64,
                                        cranelift::prelude::MemFlags::trusted(),
                                        arg_ptr,
                                        0,
                                    );
                                    let len = builder.ins().load(
                                        types::I64,
                                        cranelift::prelude::MemFlags::trusted(),
                                        arg_ptr,
                                        8,
                                    );
                                    
                                    let func_ref = self.module.declare_func_in_func(
                                        console_log_id,
                                        builder.func,
                                    );
                                    
                                    builder.ins().call(func_ref, &[ptr, len]);
                                    tracing::debug!("call: wolstn_std_console_log");
                                }
                            } else {
                                tracing::warn!("console.log called but stdlib not available for this target");
                            }
                        }
                    }
                    "error" => {
                        if instr.operands.len() > 1 {
                            if let Some(console_error_id) = self.std_decls.console_error {
                                let arg_id = &instr.operands[1];
                                if let Some(&arg_ptr) = self.values.get(arg_id) {
                                    let ptr = builder.ins().load(
                                        types::I64,
                                        cranelift::prelude::MemFlags::trusted(),
                                        arg_ptr,
                                        0,
                                    );
                                    let len = builder.ins().load(
                                        types::I64,
                                        cranelift::prelude::MemFlags::trusted(),
                                        arg_ptr,
                                        8,
                                    );
                                    
                                    let func_ref = self.module.declare_func_in_func(
                                        console_error_id,
                                        builder.func,
                                    );
                                    
                                    builder.ins().call(func_ref, &[ptr, len]);
                                    tracing::debug!("call: wolstn_std_console_error");
                                }
                            }
                        }
                    }
                    "exit" => {
                        if instr.operands.len() > 1 {
                            if let Some(process_exit_id) = self.std_decls.process_exit {
                                let arg_id = &instr.operands[1];
                                if let Some(&code) = self.values.get(arg_id) {
                                    let code_i32 = builder.ins().ireduce(types::I32, code);
                                    
                                    let func_ref = self.module.declare_func_in_func(
                                        process_exit_id,
                                        builder.func,
                                    );
                                    
                                    builder.ins().call(func_ref, &[code_i32]);
                                    tracing::debug!("call: wolstn_std_process_exit");
                                }
                            }
                        }
                    }
                    _ => {
                        tracing::warn!("unhandled stdlib function: {}", prop_name);
                    }
                }
            }
        } else {
            if let Some(prop_name) = self.prop_names.get(callee_id) {
                tracing::debug!("call to {} is NOT from wolstn import, skipping stdlib call", prop_name);
            }
        }
        
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let result = builder.ins().iconst(cl_ty, 0);
        self.values.insert(instr.id.clone(), result);
        
        Ok(())
    }

    fn lower_alloc(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        
        let slot = builder.create_sized_stack_slot(
            cranelift::prelude::StackSlotData::new(
                cranelift::prelude::StackSlotKind::ExplicitSlot,
                cl_ty.bytes(),
                0,
            ),
        );
        
        let ptr = builder.ins().stack_addr(types::I64, slot, 0);
        self.values.insert(instr.id.clone(), ptr);
        
        Ok(())
    }

    fn lower_store(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        if instr.operands.len() < 2 {
            return Ok(());
        }
        
        let ptr_id = &instr.operands[0];
        let val_id = &instr.operands[1];
        
        if let (Some(&ptr), Some(&val)) = 
            (self.values.get(ptr_id), self.values.get(val_id)) {
            builder.ins().store(
                cranelift::prelude::MemFlags::trusted(),
                val,
                ptr,
                0,
            );
        }
        
        Ok(())
    }

    fn lower_load(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
        Ok(())
    }
}
