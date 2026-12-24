//! The commit of the field with the focus, which a command runs before it replaces what that
//! field edits. The view that has the fields gives it, so the command names no view.

use std::rc::Rc;

use bae_gpui_bae_kit::BridgeError;
use gpui::{App, Task};

/// Core did not store the text of a field's write. The write itself tells the person why.
#[derive(Clone, Copy, Debug)]
pub struct FieldNotStored;

/// A command that waits for the commit ends as a cancelled one does: it sends nothing and says
/// nothing of its own.
impl From<FieldNotStored> for BridgeError {
    fn from(_: FieldNotStored) -> Self {
        Self::Cancelled
    }
}

/// Whether core stored what a field sent.
pub type Stored = Result<(), FieldNotStored>;

/// Stores the text of the field with the focus, and ends once core has answered that write. It
/// ends at once when no field has the focus and no field's write waits for its answer.
pub type CommitFields = Rc<dyn Fn(&mut App) -> Task<Stored>>;
