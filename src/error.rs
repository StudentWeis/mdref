use std::path::PathBuf;

use thiserror::Error;

/// Failures reported while discovering references or updating files.
#[derive(Error, Debug)]
pub enum MdrefError {
    /// Reading a specific file failed.
    #[error("IO error reading '{path}': {source}")]
    IoRead {
        /// Path passed to the reader.
        path: PathBuf,
        /// Underlying I/O failure.
        source: std::io::Error,
    },

    /// Writing a specific file failed.
    #[error("IO error writing '{path}': {source}")]
    IoWrite {
        /// Path passed to the writer.
        path: PathBuf,
        /// Underlying I/O failure.
        source: std::io::Error,
    },

    /// An I/O failure without additional path context.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// A path does not satisfy the operation's requirements.
    #[error("Path error for '{path}': {details}")]
    PathValidation {
        /// Path that failed validation.
        path: PathBuf,
        /// Reason the path was rejected.
        details: String,
    },

    /// A planned edit refers to an invalid source position.
    #[error("Invalid line reference at {path}:{line}: {details}")]
    InvalidLineReference {
        /// File being edited.
        path: PathBuf,
        /// Requested line number.
        line: usize,
        /// Reason the edit cannot be applied.
        details: String,
    },

    /// Encoding the command output failed.
    #[error("Serialization failed: {details}")]
    SerializationFailed {
        /// Encoder's diagnostic.
        details: String,
    },

    /// A move failed and its original state could not be fully restored.
    #[error("Operation failed and rollback also failed: {original_error}; rollback errors: {}", rollback_errors.join("; "))]
    RollbackFailed {
        /// Failure that triggered rollback.
        original_error: String,
        /// Failures encountered while undoing the move.
        rollback_errors: Vec<String>,
    },
}

/// Result returned by reference discovery and file operations.
pub type Result<T> = std::result::Result<T, MdrefError>;
