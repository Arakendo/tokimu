use std::path::PathBuf;

/// The importer-owned boundary at which a corpus operation stopped.
///
/// These stages classify diagnostics for corpus evidence. They do not admit a
/// general Tokimu asset-pipeline stage model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CorpusDiagnosticStage {
    Container,
    SourceDocument,
    ExtensionNegotiation,
    ExternalBuffer,
    AccessorDecode,
}

#[derive(Debug, thiserror::Error)]
pub enum CorpusError {
    #[error("failed to read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid GLB: {0}")]
    InvalidGlb(String),
    #[error("invalid glTF document: {0}")]
    InvalidDocument(String),
    #[error("unsupported glTF accessor: {0}")]
    UnsupportedAccessor(String),
    #[error("unsupported glTF source feature: {0}")]
    UnsupportedSourceFeature(String),
    #[error("unsupported required glTF extension `{0}`")]
    UnsupportedRequiredExtension(String),
    #[error("accessor data exceeds its buffer or buffer view: {0}")]
    AccessorRange(String),
    #[error("unsupported glTF version `{0}`")]
    UnsupportedVersion(String),
    #[error("external buffer URI `{0}` is not a local relative path")]
    UnsupportedBufferUri(String),
    #[error("missing external buffer {0}")]
    MissingBuffer(PathBuf),
    #[error(
        "external buffer {path} is shorter than declared: expected at least {expected}, got {actual}"
    )]
    ShortBuffer {
        path: PathBuf,
        expected: u64,
        actual: u64,
    },
}

impl CorpusError {
    #[must_use]
    pub const fn diagnostic_stage(&self) -> CorpusDiagnosticStage {
        match self {
            Self::InvalidGlb(_) => CorpusDiagnosticStage::Container,
            Self::Json(_)
            | Self::InvalidDocument(_)
            | Self::UnsupportedSourceFeature(_)
            | Self::UnsupportedVersion(_) => CorpusDiagnosticStage::SourceDocument,
            Self::UnsupportedRequiredExtension(_) => CorpusDiagnosticStage::ExtensionNegotiation,
            Self::Read { .. }
            | Self::UnsupportedBufferUri(_)
            | Self::MissingBuffer(_)
            | Self::ShortBuffer { .. } => CorpusDiagnosticStage::ExternalBuffer,
            Self::UnsupportedAccessor(_) | Self::AccessorRange(_) => {
                CorpusDiagnosticStage::AccessorDecode
            }
        }
    }
}

pub type CorpusResult<T> = Result<T, CorpusError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_family_has_an_importer_owned_diagnostic_stage() {
        let cases = [
            (
                CorpusError::InvalidGlb(String::new()),
                CorpusDiagnosticStage::Container,
            ),
            (
                CorpusError::InvalidDocument(String::new()),
                CorpusDiagnosticStage::SourceDocument,
            ),
            (
                CorpusError::UnsupportedRequiredExtension(String::new()),
                CorpusDiagnosticStage::ExtensionNegotiation,
            ),
            (
                CorpusError::UnsupportedSourceFeature(String::new()),
                CorpusDiagnosticStage::SourceDocument,
            ),
            (
                CorpusError::MissingBuffer(PathBuf::new()),
                CorpusDiagnosticStage::ExternalBuffer,
            ),
            (
                CorpusError::UnsupportedAccessor(String::new()),
                CorpusDiagnosticStage::AccessorDecode,
            ),
            (
                CorpusError::AccessorRange(String::new()),
                CorpusDiagnosticStage::AccessorDecode,
            ),
        ];

        for (error, expected) in cases {
            assert_eq!(error.diagnostic_stage(), expected);
        }
    }
}
