use anyhow::Result;
use cranelift::prelude::{
    types, Block, FunctionBuilder, InstBuilder, IntCC, Value,
};
use std::collections::HashMap;
use wolstn_ir::{BasicBlock, Function as IrFunction, Instr};

use crate::internal::backend::types::map_type;

pub struct FunctionLowerer {
    blocks: HashMap<i64, Block>,
    values: HashMap<String, Value>,
    has_terminator: bool,
}

impl FunctionLowerer {
    pub fn new() -> Self {
        Self {
            blocks: HashMap::new(),
            values: HashMap::new(),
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
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let placeholder = builder.ins().iconst(cl_ty, 0);
        self.values.insert(instr.id.clone(), placeholder);
        tracing::debug!("ident: {} -> placeholder", instr.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?"));
        Ok(())
    }

    fn lower_prop(&mut self, builder: &mut FunctionBuilder, instr: &Instr) -> Result<()> {
        let ty = instr.r#type.as_deref().unwrap_or("i64");
        let cl_ty = map_type(ty).unwrap_or(types::I64);
        let placeholder = builder.ins().iconst(cl_ty, 0);
        self.values.insert(instr.id.clone(), placeholder);
        tracing::debug!("prop: {:?} -> placeholder", instr.value);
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
                    builder.ins().iconst(cl_ty, s.len() as i64)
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

    fn lower_call(&mut self, _builder: &mut FunctionBuilder, _instr: &Instr) -> Result<()> {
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
