use bae_gpui::{search_card_no_matches, search_card_results};
use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, ParentElement, Styled};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.search-card.results", |_, cx| {
        // A grid stretches the slot to the whole height, as the board's preview does.
        let slot = div()
            .grid()
            .h(px(240.) - ThemeSpace::RELATED * 2.)
            .child(preview_slot("Search results", cx));
        preview(search_card_results(slot, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.search-card.no-results", |_, cx| {
        let look = BaeShotLook::COMPONENT;
        preview(search_card_no_matches(&look.strings(), look.theme(), cx))
    }),
];
