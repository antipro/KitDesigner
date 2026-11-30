use std::path::PathBuf;
use thiserror::Error;

/// Source location (1-based line and column) for GXML diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SourceSpan {
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for SourceSpan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

/// Errors produced by parsing, loading, validating, or serializing GXML.
#[derive(Debug, Error)]
pub enum GxmlError {
    #[error("GXML XML parse error at {span}: {message}")]
    Parse {
        message: String,
        span: SourceSpan,
    },

    #[error("GXML document error: {0}")]
    Document(String),

    #[error("failed to read GXML file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl GxmlError {
    pub fn parse(message: impl Into<String>, span: SourceSpan) -> Self {
        Self::Parse {
            message: message.into(),
            span,
        }
    }
}
