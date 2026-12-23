//! The entries behind the album header's ⋯.

use bae_gpui_album_tracks::{HeartMenuItem, Rate, RateMenu, SetHearted};
use bae_gpui_bae_kit::{bridge_words::BridgeText, strings::Strings, text, BridgeAlbumRating};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, WindowAction};

/// Shuffle and queue the album, which Play beside the menu starts; rate it
/// under the library's rating system; edit the release shown, open its storage,
/// export it and save it; make that release the album's primary one; and delete
/// the release or the album.
pub struct GpuiAlbumMenu {
    /// Whether the menu offers Set as primary release: the album holds another
    /// release, and the one shown is not its primary one.
    pub offers_set_as_primary: bool,
    /// The album's ratings under the library's rating system, as the album's
    /// read returned them.
    pub rating: BridgeAlbumRating,
    /// The heart the person chose, until its write returns.
    pub chosen_heart: Option<bool>,
    pub rate: Rate,
    pub set_hearted: SetHearted,
    pub shuffle: WindowAction,
    pub play_next: WindowAction,
    pub add_to_queue: WindowAction,
    /// Open the release editor: cover, fields, album and catalog search.
    pub edit: WindowAction,
    pub manage_storage: WindowAction,
    pub export: WindowAction,
    pub save_as: WindowAction,
    pub set_as_primary: WindowAction,
    pub delete_release: WindowAction,
    pub delete_album: WindowAction,
}

impl GpuiAlbumMenu {
    /// The album's rating with the chosen heart in place of the one its read
    /// holds, until the write returns.
    pub fn shown_rating(&self) -> BridgeAlbumRating {
        match (&self.rating, self.chosen_heart) {
            (BridgeAlbumRating::Heart { hearters, .. }, Some(hearted)) => {
                BridgeAlbumRating::Heart { hearted, hearters: hearters.clone() }
            }
            (rating, _) => rating.clone(),
        }
    }

    pub fn entries(&self, strings: &Strings) -> Vec<MenuEntry> {
        let item = |title: std::borrow::Cow<'static, str>, action: &WindowAction| {
            let action = action.clone();
            MenuEntry::Item(GpuiMenuItem::new(title.into_owned(), move |window, cx| {
                action(window, cx)
            }))
        };
        let mut entries = vec![
            item(text!(strings, Localizable, "Shuffle"), &self.shuffle),
            item(text!(strings, Localizable, "Play next"), &self.play_next),
            item(text!(strings, Localizable, "Add to queue"), &self.add_to_queue),
            MenuEntry::Divider,
        ];
        match self.shown_rating() {
            BridgeAlbumRating::Stars { mine, raters } => {
                let rate = RateMenu {
                    stars: mine,
                    raters: raters.as_deref().unwrap_or(&[]),
                    rate: self.rate.clone(),
                };
                entries.extend([rate.entry(strings), MenuEntry::Divider]);
            }
            BridgeAlbumRating::Heart { hearted, hearters } => {
                if let Some(hearters) = hearters {
                    let line = GpuiMenuItem::new(hearters.text(strings), |_, _| {});
                    entries.push(MenuEntry::Item(line.enabled(false)));
                }
                let heart = HeartMenuItem { hearted, set_hearted: self.set_hearted.clone() };
                entries.extend([heart.entry(strings), MenuEntry::Divider]);
            }
            BridgeAlbumRating::Hidden => {}
        }
        entries.extend([
            item(text!(strings, Localizable, "Edit…"), &self.edit),
            item(text!(strings, Localizable, "Manage storage…"), &self.manage_storage),
            item(text!(strings, Localizable, "Export…"), &self.export),
            item(text!(strings, Localizable, "Save as…"), &self.save_as),
        ]);
        if self.offers_set_as_primary {
            entries.extend([
                MenuEntry::Divider,
                item(text!(strings, Localizable, "Set as primary release"), &self.set_as_primary),
            ]);
        }
        entries.extend([
            MenuEntry::Divider,
            item(text!(strings, Localizable, "Delete release"), &self.delete_release),
            item(text!(strings, Localizable, "Delete album…"), &self.delete_album),
        ]);
        entries
    }
}
