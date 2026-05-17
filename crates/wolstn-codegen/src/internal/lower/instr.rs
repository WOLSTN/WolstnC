use anyhow::Result;
use wolstn_ir::Instr;

pub fn lower_instr(instr: &Instr) -> Result<()> {
    match instr.opcode.as_str() {
        "ret" => Ok(()),
        "jmp" => Ok(()),
        "br" => Ok(()),
        "literal" => Ok(()),
        "binary" => Ok(()),
        "call" => Ok(()),
        "alloc" => Ok(()),
        "store" => Ok(()),
        "load" => Ok(()),
        op => {
            tracing::trace!("unhandled opcode in instr module: {}", op);
            Ok(())
        }
    }
}
