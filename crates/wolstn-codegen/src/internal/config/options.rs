use std::path::PathBuf;
use std::str::FromStr;
use target_lexicon::Triple;

#[derive(Debug, Clone, Default)]
pub struct CodegenOptions {
    pub target: Target,
    pub opt_level: OptLevel,
    pub output_path: Option<PathBuf>,
    pub std_path: Option<PathBuf>,
    pub main_no_wtl: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Native,
    X86_64Linux,
    X86_64Windows,
    X86_64MacOS,
    Aarch64Linux,
    Aarch64MacOS,
    Riscv64Linux,
    Wasm32,
    BareMetal(BareMetalTarget),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BareMetalTarget {
    pub arch: BareMetalArch,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BareMetalArch {
    Arm,
    Aarch64,
    Riscv32,
    Riscv64,
    X86_64,
}

impl Default for Target {
    fn default() -> Self {
        Target::Native
    }
}

impl Target {
    pub fn to_triple(&self) -> Triple {
        match self {
            Target::Native => Triple::host(),
            Target::X86_64Linux => Triple::from_str("x86_64-unknown-linux-gnu").unwrap(),
            Target::X86_64Windows => Triple::from_str("x86_64-pc-windows-msvc").unwrap(),
            Target::X86_64MacOS => Triple::from_str("x86_64-apple-darwin").unwrap(),
            Target::Aarch64Linux => Triple::from_str("aarch64-unknown-linux-gnu").unwrap(),
            Target::Aarch64MacOS => Triple::from_str("aarch64-apple-darwin").unwrap(),
            Target::Riscv64Linux => Triple::from_str("riscv64gc-unknown-linux-gnu").unwrap(),
            Target::Wasm32 => Triple::from_str("wasm32-unknown-unknown").unwrap(),
            Target::BareMetal(bare) => {
                let triple_str = match bare.arch {
                    BareMetalArch::Arm => format!("arm-unknown-none-{}", bare.name),
                    BareMetalArch::Aarch64 => format!("aarch64-unknown-none-{}", bare.name),
                    BareMetalArch::Riscv32 => format!("riscv32imac-unknown-none-{}", bare.name),
                    BareMetalArch::Riscv64 => format!("riscv64gc-unknown-none-{}", bare.name),
                    BareMetalArch::X86_64 => format!("x86_64-unknown-none-{}", bare.name),
                };
                Triple::from_str(&triple_str).unwrap_or_else(|_| Triple::host())
            }
        }
    }

    pub fn is_bare_metal(&self) -> bool {
        matches!(self, Target::BareMetal(_))
    }

    pub fn needs_runtime(&self) -> bool {
        !self.is_bare_metal()
    }

    pub fn needs_stdlib(&self) -> bool {
        !self.is_bare_metal()
    }

    pub fn default_object_format(&self) -> ObjectFormat {
        match self {
            Target::X86_64Windows => ObjectFormat::Coff,
            Target::X86_64MacOS | Target::Aarch64MacOS => ObjectFormat::MachO,
            Target::Wasm32 => ObjectFormat::Wasm,
            _ => ObjectFormat::Elf,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectFormat {
    Elf,
    Coff,
    MachO,
    Wasm,
}

impl FromStr for Target {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "native" => Ok(Target::Native),
            "x86_64-linux" | "x86_64-unknown-linux-gnu" => Ok(Target::X86_64Linux),
            "x86_64-windows" | "x86_64-pc-windows-msvc" => Ok(Target::X86_64Windows),
            "x86_64-macos" | "x86_64-apple-darwin" => Ok(Target::X86_64MacOS),
            "aarch64-linux" | "aarch64-unknown-linux-gnu" => Ok(Target::Aarch64Linux),
            "aarch64-macos" | "aarch64-apple-darwin" => Ok(Target::Aarch64MacOS),
            "riscv64-linux" | "riscv64gc-unknown-linux-gnu" => Ok(Target::Riscv64Linux),
            "wasm32" | "wasm32-unknown-unknown" => Ok(Target::Wasm32),
            s if s.starts_with("bare-") => {
                let parts: Vec<&str> = s[5..].split('-').collect();
                if parts.is_empty() {
                    return Err("bare metal target requires architecture".to_string());
                }
                let arch = match parts[0] {
                    "arm" => BareMetalArch::Arm,
                    "aarch64" => BareMetalArch::Aarch64,
                    "riscv32" => BareMetalArch::Riscv32,
                    "riscv64" => BareMetalArch::Riscv64,
                    "x86_64" => BareMetalArch::X86_64,
                    _ => return Err(format!("unknown bare metal architecture: {}", parts[0])),
                };
                let name = parts.get(1).unwrap_or(&"none").to_string();
                Ok(Target::BareMetal(BareMetalTarget { arch, name }))
            }
            _ => Err(format!("unknown target: {}", s)),
        }
    }
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Target::Native => write!(f, "native"),
            Target::X86_64Linux => write!(f, "x86_64-linux"),
            Target::X86_64Windows => write!(f, "x86_64-windows"),
            Target::X86_64MacOS => write!(f, "x86_64-macos"),
            Target::Aarch64Linux => write!(f, "aarch64-linux"),
            Target::Aarch64MacOS => write!(f, "aarch64-macos"),
            Target::Riscv64Linux => write!(f, "riscv64-linux"),
            Target::Wasm32 => write!(f, "wasm32"),
            Target::BareMetal(bare) => write!(f, "bare-{}-{}", 
                match bare.arch {
                    BareMetalArch::Arm => "arm",
                    BareMetalArch::Aarch64 => "aarch64",
                    BareMetalArch::Riscv32 => "riscv32",
                    BareMetalArch::Riscv64 => "riscv64",
                    BareMetalArch::X86_64 => "x86_64",
                },
                bare.name
            ),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub enum OptLevel {
    #[default]
    O0,
    O1,
    O2,
    O3,
}

impl OptLevel {
    pub fn to_cranelift(&self) -> &str {
        match self {
            OptLevel::O0 => "none",
            OptLevel::O1 => "speed",
            OptLevel::O2 => "speed_and_size",
            OptLevel::O3 => "all",
        }
    }
}

impl FromStr for OptLevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "0" => Ok(OptLevel::O0),
            "1" => Ok(OptLevel::O1),
            "2" => Ok(OptLevel::O2),
            "3" => Ok(OptLevel::O3),
            _ => Err(format!("invalid optimization level: {}", s)),
        }
    }
}
