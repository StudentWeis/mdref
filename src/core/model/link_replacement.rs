/// A pending replacement: which line/column to find the old pattern, and what to replace it with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkReplacement {
    /// One-based line number in the Markdown source.
    pub line: usize,
    /// One-based source column.
    pub column: usize,
    /// Text to locate at the recorded position.
    pub old_pattern: String,
    /// Text to insert in place of the old pattern.
    pub new_pattern: String,
}
