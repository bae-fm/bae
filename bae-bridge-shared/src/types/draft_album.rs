//! The library album an import's draft or a release editor's form files
//! under.

use super::BridgeCreditLine;

/// The library album a draft files under when it is written: an import's, or
/// a library release's editor's. Mirrors `bae_import::DraftAlbum`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDraftAlbum {
    /// A new album, because the person picked none and the draft's records
    /// name none the library holds.
    New,
    /// A new album the person picked, over what the records name.
    PickedNew,
    /// The album the draft's records name; for a library release with no
    /// catalog applied, the album it is in.
    Named { album_id: String, line: BridgeAlbumLine },
    /// The album the person picked, over what the records name.
    Picked { album_id: String, line: BridgeAlbumLine },
}

/// How the album pick names a library album: its title, then its credit
/// line when the album credits anyone. Mirrors `bae_import::AlbumLine`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumLine {
    Untitled {
        artist_line: Option<BridgeCreditLine>,
    },
    /// The album credits no one, so its title names it alone.
    TitleAlone {
        title: String,
    },
    TitleAndPeople {
        title: String,
        artist_line: BridgeCreditLine,
    },
}

#[cfg(desktop)]
mirror_enum! {
    BridgeAlbumLine = bae_import::AlbumLine,
    from_core: pub fn,
    variants: {
        Untitled { artist_line },
        TitleAlone { title },
        TitleAndPeople { title, artist_line },
    },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeDraftAlbum = bae_import::DraftAlbum,
    from_core: pub fn,
    variants: {
        New,
        PickedNew,
        Named { album_id, line: (BridgeAlbumLine) },
        Picked { album_id, line: (BridgeAlbumLine) },
    },
}

#[cfg(desktop)]
impl crate::DetailValue for BridgeDraftAlbum {
    type Core = bae_import::DraftAlbum;
}
