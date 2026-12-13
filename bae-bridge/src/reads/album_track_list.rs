//! The tracks, by side, of the release the album page shows.

use crate::types::BridgeAlbumDetailRequest;
use crate::types::{BridgeRevealedTrack, BridgeTrackGroup};
use bae_records::records::release_detail::{ReleaseAlbumFacts, ReleaseTrackList};
use bae_store::{DbError, Store};

// The tracks, by side, of the release the page of the album `album` shows (the
// one that holds the track `track`, else `chosen`, else the primary release;
// `track` and `chosen` name nothing when empty), each with the rating it shows,
// with each side's time and where its second column starts, and the place of
// `track` among them, as the JSON array of its group, its place in the group
// and its place in a single list that includes headings and side times.
// Each counts from 0. NULL when the request names no track or the
// shown release lacks it. A compilation's rows show each track's artist. No
// row for an album the library does not hold or that has no releases.
coven::read!(
    AlbumTrackListOf(album: String, chosen: String, track: String) {
        revealed_place: Option<String>,
    }
    record Option<BridgeAlbumTrackList> {
        track_groups: Vec<crate::types::BridgeTrackGroup> =
            crate::reads::album_track_list::track_groups(list, facts)?,
        revealed_track: Option<crate::types::BridgeRevealedTrack> =
            crate::reads::album_track_list::revealed_track(revealed_place)?,
    },
    r#"
    SELECT list.*, facts.*,
           CASE WHEN :track <> '' THEN
               (SELECT json_array(grouped.key, held.key,
                           held.key + (grouped.value ->> 'side_kind' <> 'flat')
                           + COALESCE((
                               SELECT SUM(json_array_length(earlier.value, '$.tracks')
                                          + (earlier.value ->> 'side_kind' <> 'flat')
                                          + (earlier.value ->> 'shows_time' = 1
                                             AND earlier.value ->> 'total_duration_ms' > 0))
                               FROM json_each(list.groups) AS earlier
                               WHERE earlier.key < grouped.key
                           ), 0))
                FROM json_each(list.groups) AS grouped,
                     json_each(grouped.value, '$.tracks') AS held
                WHERE held.value ->> '$.id' = :track)
           END AS revealed_place
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
      ON ordered.ordered_index = shown.shown_release_index
    JOIN @bae_records::records::release_detail::ReleaseTrackList(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS list
      ON list.track_list_release_id = ordered.ordered_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = :album
"#
);

/// The release's tracks by side, as the page's rows show them.
pub(crate) fn track_groups(
    list: ReleaseTrackList,
    facts: ReleaseAlbumFacts,
) -> Result<Vec<BridgeTrackGroup>, DbError> {
    let is_compilation = facts.is_compilation();
    Ok(list
        .track_groups()?
        .into_iter()
        .map(|group| BridgeTrackGroup::from_raw(group, is_compilation))
        .collect())
}

/// The places the JSON array `place` names, grouped and in one list.
pub(crate) fn revealed_track(
    place: Option<String>,
) -> Result<Option<BridgeRevealedTrack>, DbError> {
    place
        .map(|place| {
            let (group_index, track_index, item_index) =
                serde_json::from_str::<(u32, u32, u32)>(&place).map_err(|error| {
                    DbError::unreadable_json("the revealed track's place", &place, error)
                })?;
            Ok(BridgeRevealedTrack { group_index, track_index, item_index })
        })
        .transpose()
}

fn params(request: &BridgeAlbumDetailRequest) -> AlbumTrackListOfParams {
    AlbumTrackListOfParams {
        album: request.album_id.clone(),
        chosen: request.chosen_release_id.clone().unwrap_or_default(),
        track: request.track_id.clone().unwrap_or_default(),
    }
}

/// Follow the track list of the album the request names, from none, of the
/// release the request chose or holds the track it names.
pub fn subscribe_album_track_list(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgeAlbumDetailRequest>,
    Option<BridgeAlbumTrackList>,
    DbError,
> {
    store
        .subscribe_reconfigurable(None::<BridgeAlbumDetailRequest>, |request| {
            Ok(coven::Maybe::new(request.clone(), params))
        })
        .process(|_, rows| {
            let list = rows.map(|(_, rows)| AlbumTrackListOfRow::records(rows));
            Ok(list.transpose()?.flatten())
        })
}

/// The track list of the album `request` names, read once. `None` for an
/// unknown album, or one with no releases.
#[cfg(test)]
pub async fn find_album_track_list(
    store: &Store,
    request: &BridgeAlbumDetailRequest,
) -> Result<Option<BridgeAlbumTrackList>, DbError> {
    let statement = params(request);
    store
        .read(move |sql| Ok(sql.reads(&statement)?))
        .process(|rows| Ok(AlbumTrackListOfRow::records(rows)?))
        .await
}

#[cfg(test)]
#[path = "album_track_list_tests.rs"]
mod tests;
