use anyhow::Result;
use gimli::write::{
    Address, AttributeValue, DwarfUnit, EndianVec, Range, RangeList, Sections,
};
use gimli::{Encoding, Format, LittleEndian, DW_LANG_C99, DW_TAG_subprogram};
use std::collections::HashMap;

pub struct DebugInfoBuilder {
    dwarf: DwarfUnit,
    functions: Vec<FunctionDebugInfo>,
    symbol_indices: HashMap<String, usize>,
    next_symbol: usize,
}

#[derive(Clone)]
pub struct FunctionDebugInfo {
    pub name: String,
    pub start: u64,
    pub size: u64,
    pub source_file: Option<String>,
    pub source_line: Option<u32>,
}

impl DebugInfoBuilder {
    pub fn new() -> Self {
        let encoding = Encoding {
            format: Format::Dwarf32,
            version: 5,
            address_size: 8,
        };

        Self {
            dwarf: DwarfUnit::new(encoding),
            functions: Vec::new(),
            symbol_indices: HashMap::new(),
            next_symbol: 0,
        }
    }

    pub fn add_function(&mut self, func: FunctionDebugInfo) {
        if !self.symbol_indices.contains_key(&func.name) {
            self.symbol_indices.insert(func.name.clone(), self.next_symbol);
            self.next_symbol += 1;
        }
        self.functions.push(func);
    }

    pub fn build(mut self) -> Result<DebugSections> {
        let root = self.dwarf.unit.root();

        self.dwarf.unit.get_mut(root).set(
            gimli::DW_AT_producer,
            AttributeValue::String("wolstnc".as_bytes().to_vec()),
        );

        self.dwarf.unit.get_mut(root).set(
            gimli::DW_AT_language,
            AttributeValue::Language(DW_LANG_C99),
        );

        self.dwarf.unit.get_mut(root).set(
            gimli::DW_AT_name,
            AttributeValue::String("hello.ts".as_bytes().to_vec()),
        );

        let comp_dir = std::env::current_dir()?;
        self.dwarf.unit.get_mut(root).set(
            gimli::DW_AT_comp_dir,
            AttributeValue::String(comp_dir.to_string_lossy().as_bytes().to_vec()),
        );

        let mut ranges = Vec::new();
        for func in &self.functions {
            let sym_idx = self.symbol_indices.get(&func.name).copied().unwrap_or(0);
            ranges.push(Range::StartLength {
                begin: Address::Symbol {
                    symbol: sym_idx,
                    addend: 0,
                },
                length: func.size,
            });
        }

        if !ranges.is_empty() {
            let range_list = RangeList(ranges);
            let range_list_id = self.dwarf.unit.ranges.add(range_list);
            self.dwarf.unit.get_mut(root).set(
                gimli::DW_AT_ranges,
                AttributeValue::RangeListRef(range_list_id),
            );
        }

        let functions = self.functions.clone();
        for func in &functions {
            self.add_function_die(func)?;
        }

        let mut sections = Sections::new(EndianVec::new(LittleEndian));
        self.dwarf.write(&mut sections)?;

        Ok(DebugSections {
            debug_info: sections.debug_info.0.into_vec(),
            debug_abbrev: sections.debug_abbrev.0.into_vec(),
            debug_str: sections.debug_str.0.into_vec(),
            debug_line: sections.debug_line.0.into_vec(),
            debug_line_str: sections.debug_line_str.0.into_vec(),
            debug_ranges: sections.debug_ranges.0.into_vec(),
            debug_rnglists: sections.debug_rnglists.0.into_vec(),
        })
    }

    fn add_function_die(&mut self, func: &FunctionDebugInfo) -> Result<()> {
        let root = self.dwarf.unit.root();

        let func_die = self.dwarf.unit.add(root, DW_TAG_subprogram);

        self.dwarf.unit.get_mut(func_die).set(
            gimli::DW_AT_name,
            AttributeValue::String(func.name.as_bytes().to_vec()),
        );

        self.dwarf.unit.get_mut(func_die).set(
            gimli::DW_AT_linkage_name,
            AttributeValue::String(func.name.as_bytes().to_vec()),
        );

        let sym_idx = self.symbol_indices.get(&func.name).copied().unwrap_or(0);
        self.dwarf.unit.get_mut(func_die).set(
            gimli::DW_AT_low_pc,
            AttributeValue::Address(Address::Symbol {
                symbol: sym_idx,
                addend: 0,
            }),
        );

        self.dwarf.unit.get_mut(func_die).set(
            gimli::DW_AT_high_pc,
            AttributeValue::Udata(func.size),
        );

        self.dwarf.unit.get_mut(func_die).set(
            gimli::DW_AT_external,
            AttributeValue::FlagPresent,
        );

        Ok(())
    }
}

pub struct DebugSections {
    pub debug_info: Vec<u8>,
    pub debug_abbrev: Vec<u8>,
    pub debug_str: Vec<u8>,
    pub debug_line: Vec<u8>,
    pub debug_line_str: Vec<u8>,
    pub debug_ranges: Vec<u8>,
    pub debug_rnglists: Vec<u8>,
}

impl Default for DebugInfoBuilder {
    fn default() -> Self {
        Self::new()
    }
}
