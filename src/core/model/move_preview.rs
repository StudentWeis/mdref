use std::path::PathBuf;

use super::LinkReplacement;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Why links in a file must change.
pub enum MoveChangeKind {
    /// A reference points to the moved target.
    ReferenceUpdate,
    /// A link starts inside the moved file.
    MovedFileUpdate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Planned edits to one file.
pub struct MoveChange {
    /// File containing the link or links.
    pub path: PathBuf,
    /// Reason this file needs an edit.
    pub kind: MoveChangeKind,
    /// Link edits planned for this file.
    pub replacements: Vec<LinkReplacement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Files and edits affected by a proposed move.
pub struct MovePreview {
    /// Original path of the move target.
    pub source: PathBuf,
    /// Requested path after the move.
    pub destination: PathBuf,
    /// Files whose links would change.
    pub changes: Vec<MoveChange>,
}
