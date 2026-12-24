//! What a row's menu offers, grouped as the pane for several folders groups it: the same offers,
//! in the same order, so nothing is on one and missing from the other.

use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use bae_gpui_services::{
    candidate_action_label::CandidateActionLabel,
    import_candidate_action_offer::ImportCandidateActionOffer,
};

use crate::{import_bulk_action_group::ImportBulkActionGroup, PerformOffer};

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
    for group in ImportBulkActionGroup::ALL {
        let mut offers =
            menu.offers.iter().filter(|offer| group.actions().contains(&offer.action)).peekable();
        if offers.peek().is_some() && !entries.is_empty() {
            entries.push(MenuEntry::Divider);
        }
        for offer in offers {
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
