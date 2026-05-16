#[derive(Debug, thiserror::Error)]
pub enum CodegenError {
    #[error("unsupported target: {0}")]
    UnsupportedTarget(String),
    #[error("codegen failed: {0}")]
    CodegenFailed(String),
}
