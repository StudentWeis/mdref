/// Source edits to a Markdown link.
pub mod link_replacement;
/// Descriptions of proposed file and link changes.
pub mod move_preview;
/// State needed to roll back an interrupted move.
pub mod move_transaction;
/// Markdown reference locations and link kinds.
pub mod reference;

pub use link_replacement::LinkReplacement;
pub use move_preview::{MoveChange, MoveChangeKind, MovePreview};
pub use move_transaction::MoveTransaction;
pub use reference::{LinkType, Reference};
