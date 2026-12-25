//! A screen reader's requests to a control that says whether it is open.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AccessibleAction, ElementId};

use crate::FakeApp;

/// Each request a screen reader makes to open and close a control that starts closed, in turn,
/// with whether the control is open after it. Windows asks a control that says whether it is open
/// to expand or collapse. Linux and macOS ask it for a click.
pub const OPENS_AND_CLOSES: [(&str, AccessibleAction, bool); 6] = [
    ("Collapse a closed control", AccessibleAction::Collapse, false),
    ("Expand a closed control", AccessibleAction::Expand, true),
    ("Expand an open control", AccessibleAction::Expand, true),
    ("Collapse an open control", AccessibleAction::Collapse, false),
    ("Click a closed control", AccessibleAction::Click, true),
    ("Click an open control", AccessibleAction::Click, false),
];

/// Makes each request of [`OPENS_AND_CLOSES`] of the control `id` and checks what it reports
/// after each.
pub fn screen_reader_opens_and_closes(
    app: &mut FakeApp,
    window: &mut HarnessWindow,
    id: impl Into<ElementId>,
) {
    let id = id.into();
    window.activate_accessibility();
    app.settle().expect("the app settles");
    assert_eq!(window.node_of_element(&id)["aria"]["expanded"], false, "{id:?} starts closed");
    for (request, action, open) in OPENS_AND_CLOSES {
        app.counted(WorkBudget::discrete(request), |_| {
            let node = window.node_of_element(&id);
            window.screen_reader_asks(action, &node);
        });
        let reported = window.node_of_element(&id)["aria"]["expanded"].clone();
        assert_eq!(reported, open, "{request}: {id:?}");
    }
}
