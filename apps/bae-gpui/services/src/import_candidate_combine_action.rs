//! Combining the selected folders into one release. The order the folders play in, their disc
//! layout and the release name are core's: all three become the combined candidate's own draft,
//! which the pane edits and *Keep as separate releases* undoes. The folders that go in are the
//! selected ones the list shows.

use gpui::{App, Entity, Task};

use crate::{commit_fields::FieldNotStored, import_selection::ImportSelection, ui_store::UiStore};

/// The selection's *Combine*. [`ImportSelection`] selects the combined release, and the action
/// reveals it while the person is still in Import. A failure leaves the selection as it was, for
/// another attempt.
pub enum ImportCandidateCombineAction {}

impl ImportCandidateCombineAction {
    /// Combines the selection once `before` stores the field.
    pub fn run(
        selection: &Entity<ImportSelection>,
        ui: &Entity<UiStore>,
        before: Task<Result<(), FieldNotStored>>,
        cx: &mut App,
    ) {
        let ui = ui.clone();
        selection.update(cx, |selection, cx| {
            selection.combine(
                before,
                move |release, cx| {
                    ui.update(cx, |ui, cx| ui.reveal_import_candidate_if_importing(release, cx));
                },
                cx,
            )
        });
    }
}
