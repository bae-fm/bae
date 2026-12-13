//! The card the album grid and person pages show.

use crate::{BridgeAlbum, BridgeCreditLine};
use bae_records::records::fragments::AlbumSummary;
use bae_store::DbError;

// Each album card the grid shows: its summary, and whether another device
// alone holds the audio of its primary release.
coven::fragment!(
    AlbumGridCard { primary_release_unplayable: bool }
    record BridgeAlbumAppearance {
        album: crate::BridgeAlbum = crate::reads::album_card::album_of(summary)?,
        primary_release_unplayable,
        display_artist_line: Option<crate::BridgeCreditLine> =
            crate::reads::album_card::own_artist_line(summary)?,
    },
    r#"
    SELECT summary.*,
           EXISTS (SELECT 1
                   FROM @bae_records::release_storage::ReleaseStorage AS storage
                   WHERE storage.release_id = summary.primary_release
                     AND storage.audio_elsewhere_device IS NOT NULL)
               AS primary_release_unplayable
    FROM @bae_records::records::fragments::AlbumSummary AS summary
"#
);

/// The album `summary` is of, with its cover.
pub fn album_of(summary: AlbumSummary) -> Result<BridgeAlbum, DbError> {
    Ok(bridge_album(summary.into_row()?.process()?))
}

/// The app's album of the decoded summary, with the cover of its primary
/// release.
pub fn bridge_album(album: bae_records::DbAlbumSummary) -> BridgeAlbum {
    BridgeAlbum {
        cover: bae_records::cover_ref(&album.primary_release_id, album.cover_version),
        id: album.id,
        title: album.title,
        year: album.year,
        is_compilation: album.is_compilation,
        artist_line: album.artist_line,
        primary_release_id: album.primary_release_id,
    }
}

/// The credit line of every credit of the album `summary` is of: the line a
/// card of the flat grid shows.
fn own_artist_line(summary: AlbumSummary) -> Result<Option<BridgeCreditLine>, DbError> {
    Ok(Some(summary.into_row()?.process()?.artist_line))
}
