use std::{
    fmt::{self, Display, Formatter},
    path::PathBuf,
};

/// The type of Markdown link that produced this reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkType {
    /// An inline link: `[text](url)` or `![alt](url)`
    Inline,
    /// A link reference definition: `[label]: url`
    ReferenceDefinition,
}

/// Struct to hold reference information
#[derive(Debug)]
pub struct Reference {
    /// File containing the link or links.
    pub path: PathBuf,
    /// One-based line number in the Markdown source.
    pub line: usize,
    /// One-based source column.
    pub column: usize,
    /// Link destination as recorded by the parser.
    pub link_text: String,
    /// Syntax used by this reference.
    pub link_type: LinkType,
}

impl Reference {
    /// Constructor for References (defaults to Inline link type for backward compatibility)
    #[must_use]
    pub const fn new(path: PathBuf, line: usize, column: usize, link_text: String) -> Self {
        Self {
            path,
            line,
            column,
            link_text,
            link_type: LinkType::Inline,
        }
    }

    /// Constructor for References with explicit link type
    #[must_use]
    pub const fn with_link_type(
        path: PathBuf,
        line: usize,
        column: usize,
        link_text: String,
        link_type: LinkType,
    ) -> Self {
        Self {
            path,
            line,
            column,
            link_text,
            link_type,
        }
    }
}

impl Display for Reference {
    /// Format as "path:line:column - `link_text`"
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{} - {}",
            self.path.display(),
            self.line,
            self.column,
            self.link_text
        )
    }
}
