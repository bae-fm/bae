//! What the reads of a candidate's draft and of a release editor's form
//! share: the album a draft files its release under, and artist assignments
//! with their picked artists as the library holds them. A candidate's draft values, and the columns its tables store
//! an assignment in, are `import_state::draft_values`'; a release editor
//! holds its form itself, and binds its artists as JSON
//! (`release_edit::form_assignments`).

pub mod album;
pub mod assignments;

pub use album::DraftAlbumRow;

pub use assignments::{assignment_kind_column, assignments_of, decoded, StoredAssignment};
