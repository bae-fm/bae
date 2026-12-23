//! The columns of the Storage Manager's table.

use std::borrow::Cow;

use bae_gpui_bae_kit::{strings::Strings, text, BridgeStorageSortField};
use gpui::{px, Pixels};
use serde::{Deserialize, Serialize};

/// One column, in the order of the standard layout. A person resizes, reorders and hides
/// columns, which `StorageTableLayout` keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StorageTableColumn {
    Release,
    Artist,
    Media,
    Storage,
    Files,
    Size,
    DateAdded,
}

impl StorageTableColumn {
    pub const ALL: [Self; 7] = [
        Self::Release,
        Self::Artist,
        Self::Media,
        Self::Storage,
        Self::Files,
        Self::Size,
        Self::DateAdded,
    ];

    pub fn title(self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Release => text!(strings, Localizable, "Release"),
            Self::Artist => text!(strings, Localizable, "Artist"),
            Self::Media => text!(strings, Core, "core.release.media"),
            Self::Storage => text!(strings, Localizable, "Storage"),
            Self::Files => text!(strings, Localizable, "Files"),
            Self::Size => text!(strings, Localizable, "Size"),
            Self::DateAdded => text!(strings, Localizable, "Date added"),
        }
    }

    /// The width in the standard layout.
    pub fn width(self) -> Pixels {
        px(match self {
            Self::Release => 280.,
            Self::Artist => 200.,
            Self::Media => 80.,
            Self::Storage => 190.,
            Self::Files => 60.,
            Self::Size => 100.,
            Self::DateAdded => 120.,
        })
    }

    pub fn min_width(self) -> Pixels {
        px(match self {
            Self::Release => 280.,
            Self::Artist => 100.,
            Self::Media => 60.,
            Self::Storage => 150.,
            Self::Files => 44.,
            Self::Size => 70.,
            Self::DateAdded => 80.,
        })
    }

    /// The field core sorts the list by for this column.
    pub fn sort_field(self) -> BridgeStorageSortField {
        match self {
            Self::Release => BridgeStorageSortField::AlbumTitle,
            Self::Artist => BridgeStorageSortField::ArtistNames,
            Self::Media => BridgeStorageSortField::Media,
            Self::Storage => BridgeStorageSortField::Storage,
            Self::Files => BridgeStorageSortField::FileCount,
            Self::Size => BridgeStorageSortField::TotalSize,
            Self::DateAdded => BridgeStorageSortField::DateAdded,
        }
    }

    /// The release column names each row, so it always shows.
    pub fn hideable(self) -> bool {
        self != Self::Release
    }

    /// Whether the column's values are numbers, which end at the column's trailing edge.
    pub fn numeric(self) -> bool {
        matches!(self, Self::Files | Self::Size)
    }
}
