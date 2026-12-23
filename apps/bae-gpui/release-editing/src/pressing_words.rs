//! What one pressing's cells say.

use bae_gpui_bae_kit::{
    bridge_words::{Stated, StatedValue},
    strings::Strings,
    text, BridgePressing, BridgeTextStatement,
};
use gpui::SharedString;

use crate::GpuiSourcedValue;

/// The words of the cells before the details, which the table measures to size its columns
/// and the row draws.
pub(crate) struct PressingWords {
    pub(crate) year: GpuiSourcedValue,
    /// Every label the records state, which core lists each name once.
    pub(crate) label: SharedString,
    pub(crate) catalog: GpuiSourcedValue,
    pub(crate) country: GpuiSourcedValue,
    pub(crate) format: GpuiSourcedValue,
}

impl PressingWords {
    pub(crate) fn new(pressing: &BridgePressing, strings: &Strings) -> Self {
        fn sourced<T: Stated>(statements: &[T], strings: &Strings) -> GpuiSourcedValue {
            let values: Vec<StatedValue> =
                statements.iter().map(|statement| statement.stated(strings)).collect();
            GpuiSourcedValue::new(&values, strings)
        }
        let names: Vec<&str> =
            pressing.labels.iter().flat_map(|line| &line.names).map(String::as_str).collect();
        let numbers: Vec<BridgeTextStatement> =
            pressing.labels.iter().flat_map(|line| line.catalog_numbers.clone()).collect();
        Self {
            year: sourced(&pressing.years, strings),
            label: names.join(&text!(strings, Core, "core.label.list_separator")).into(),
            catalog: sourced(&numbers, strings),
            country: sourced(&pressing.areas, strings),
            format: sourced(&pressing.media, strings),
        }
    }
}
