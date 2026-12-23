//! The commit of the field with the focus, which a command runs before it replaces what that
//! field edits. The view that has the fields gives it, so the command names no view.

use std::rc::Rc;

use gpui::{App, Task};

/// Stores the text of the field with the focus, and ends once core has answered that write. It
/// ends at once when no field has the focus.
pub type CommitFields = Rc<dyn Fn(&mut App) -> Task<()>>;
