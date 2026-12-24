//! What a row's menu offers: core's offers in its order, with a divider between groups.

use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use bae_gpui_services::{
    candidate_action_label::CandidateActionLabel,
    import_candidate_action_offer::ImportCandidateActionOffer,
};

use crate::PerformOffer;

/// What a row's menu acts on: that row alone, or the selection it is part of.
pub struct CandidateActionMenu {
    pub offers: Vec<ImportCandidateActionOffer>,
    /// Whether the menu is a selection's rather than one row's.
    pub is_selection: bool,
}

/// The menu's lines. One row's menu names its actions for that row; a selection's names each with
/// how many folders it applies to.
pub fn candidate_action_menu_items(
    menu: CandidateActionMenu,
    perform: &PerformOffer,
    strings: &Strings,
) -> Vec<MenuEntry> {
    let mut entries = Vec::new();
    for (index, group) in menu.offers.chunk_by(|a, b| a.group == b.group).enumerate() {
        if index > 0 {
            entries.push(MenuEntry::Divider);
        }
        for offer in group {
            let title = if menu.is_selection {
                offer.action.label_with_count(offer.applicable, strings)
            } else {
                offer.action.row_label(strings)
            };
            let (chosen, perform) = (offer.clone(), perform.clone());
            let item = GpuiMenuItem::new(title, move |window, cx| {
                perform(chosen.clone(), window, cx);
            });
            entries.push(MenuEntry::Item(item.enabled(offer.enabled)));
        }
    }
    entries
}
