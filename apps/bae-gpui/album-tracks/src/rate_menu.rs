//! The Rate submenu of a track's menu and an album's.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, StarsNumber},
    strings::Strings,
    text, BridgeRater, BridgeStars,
};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, MenuSubmenu};
use gpui::{App, Window};

/// Rate with these stars, or clear the rating with none.
pub type Rate = Rc<dyn Fn(Option<BridgeStars>, &mut Window, &mut App)>;

/// The five ratings from five stars down to one, each drawn as its stars with
/// the person's own checked, then Clear rating. An album's submenu leads with a
/// line of who rated it.
pub struct RateMenu<'a> {
    /// The stars the person gave the track or album, if they did.
    pub stars: Option<BridgeStars>,
    /// Who rated the album. Empty for a track, whose rating names nobody, and
    /// for an album nobody rated.
    pub raters: &'a [BridgeRater],
    pub rate: Rate,
}

impl RateMenu<'_> {
    pub fn entry(&self, strings: &Strings) -> MenuEntry {
        let mut entries = Vec::new();
        if !self.raters.is_empty() {
            let line = GpuiMenuItem::new(self.raters.text(strings), |_, _| {});
            entries.push(MenuEntry::Item(line.enabled(false)));
            entries.push(MenuEntry::Divider);
        }
        use BridgeStars::{Five, Four, One, Three, Two};
        for choice in [Five, Four, Three, Two, One] {
            let title = text!(strings, Localizable, "%lld of 5 stars", choice.number());
            let rate = self.rate.clone();
            let item = GpuiMenuItem::new(title.into_owned(), move |window, cx| {
                rate(Some(choice), window, cx)
            })
            .stars(choice)
            .checked(self.stars == Some(choice));
            entries.push(MenuEntry::Item(item));
        }
        entries.push(MenuEntry::Divider);
        let rate = self.rate.clone();
        let clear = text!(strings, Localizable, "Clear rating").into_owned();
        let clear = GpuiMenuItem::new(clear, move |window, cx| rate(None, window, cx));
        entries.push(MenuEntry::Item(clear.enabled(self.stars.is_some())));
        MenuEntry::Submenu(MenuSubmenu {
            id: "rate".into(),
            title: text!(strings, Localizable, "Rate").into_owned().into(),
            entries: entries.into(),
            accessory: None,
            opened: None,
        })
    }
}
