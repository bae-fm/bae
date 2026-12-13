use super::{BridgeCreditLine, BridgeImageRef};

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbum {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub is_compilation: bool,
    /// The album's credit line: each credit's printed name, with the join its
    /// source prints after it. The apps word it in the viewer's language.
    pub artist_line: BridgeCreditLine,
    /// The album's primary release, its lowest-ordered one: it provides the
    /// album's cover art and is the default playback target.
    /// `set_album_primary_release` orders another release first.
    pub primary_release_id: String,
    /// Reference to the album's cover (the primary release's cover), or `None`
    /// when it has no cover. The UI fetches the bytes by id and caches under
    /// `(id, version)`; the version moves when the cover changes.
    pub cover: Option<BridgeImageRef>,
}

mirror_struct! {
    BridgeAlbum = bae_views::album_detail::AlbumSummary,
    from_core: pub fn,
    fields: {
        id,
        title,
        year,
        is_compilation,
        artist_line,
        primary_release_id,
        cover,
    },
}
