//! Which transfers the person paused, as the Settings sidebar flags them.

use bae_gpui_bae_kit::{strings::Strings, text};
use gpui::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PausedTransfers {
    Uploads,
    Downloads,
    Both,
}

impl PausedTransfers {
    /// What is paused, or nothing when nothing is known to be: `downloads` is
    /// `None` before core says whether they are.
    pub(crate) fn new(uploads: bool, downloads: Option<bool>) -> Option<Self> {
        match (uploads, downloads == Some(true)) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::Uploads),
            (false, true) => Some(Self::Downloads),
            (false, false) => None,
        }
    }

    pub(crate) fn arrow(self) -> &'static str {
        match self {
            Self::Uploads => "\u{2191}",
            Self::Downloads => "\u{2193}",
            Self::Both => "\u{21C5}",
        }
    }

    /// The words a screen reader hears.
    pub(crate) fn spoken(self, strings: &Strings) -> SharedString {
        match self {
            Self::Uploads => text!(strings, Localizable, "Uploads paused"),
            Self::Downloads => text!(strings, Localizable, "Downloads paused"),
            Self::Both => text!(strings, Localizable, "Uploads and downloads paused"),
        }
        .into_owned()
        .into()
    }
}
