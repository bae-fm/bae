//! The words of the Found filter's entries.

use bae_gpui_bae_kit::{strings::Strings, text, BridgePendingFilter};

pub(crate) fn label(filter: BridgePendingFilter, strings: &Strings) -> String {
    match filter {
        BridgePendingFilter::All => text!(strings, Localizable, "All"),
        BridgePendingFilter::NeedsYou => text!(strings, Localizable, "Needs you"),
        BridgePendingFilter::InProgress => text!(strings, Localizable, "In progress"),
        BridgePendingFilter::Identified => text!(strings, Localizable, "Identified"),
        BridgePendingFilter::Unmatched => text!(strings, Localizable, "Unmatched"),
        BridgePendingFilter::NotLookedUp => text!(strings, Localizable, "Not looked up"),
    }
    .into_owned()
}

/// The entry's name with how many rows it holds, for the menu's line, where the number has no
/// place of its own.
pub(crate) fn label_with_count(
    filter: BridgePendingFilter,
    count: u32,
    strings: &Strings,
) -> String {
    let label = label(filter, strings);
    text!(strings, Localizable, "%@ (%lld)", label.as_str(), count).into_owned()
}
