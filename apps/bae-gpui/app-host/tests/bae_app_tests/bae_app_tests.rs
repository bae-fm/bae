mod now_playing_bar_order_tests;
mod sort_criteria_row_tests;

use bae_gpui_bae_kit::BridgeSortDirection;
use bae_gpui_services::sort_criterion_representable::SortCriterionField;

use crate::{
    layer_window::LayerWindow,
    sort_row::{sort_row, SortRow},
};

/// The fields the row sorts by, in their precedence, and whether each ascends.
pub(crate) fn terms(window: &LayerWindow<SortRow>) -> Vec<(&'static str, bool)> {
    window.view.read_with(&window.component.app.cx, |row, _| {
        row.criteria
            .terms()
            .iter()
            .map(|(field, direction)| (field.name(), *direction == BridgeSortDirection::Ascending))
            .collect()
    })
}
