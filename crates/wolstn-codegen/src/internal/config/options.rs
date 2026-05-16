use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct CodegenOptions {
    pub target: Target,
    pub opt_level: OptLevel,
    pub output_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub enum Target {
    #[default]
    Native,
}

#[derive(Debug, Clone, Default)]
pub enum OptLevel {
    #[default]
    O0,
    O1,
    O2,
    O3,
}
