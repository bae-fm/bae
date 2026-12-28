//! The tracks, by side, of the release the album page shows.

use crate::types::BridgeAlbumDetailRequest;
use crate::types::BridgeTrackGroup;
use bae_bridge_shared::reads::current_track::CurrentTrackMark;
use bae_records::records::release_detail::{ReleaseAlbumFacts, ReleaseTrackList};
use bae_store::{DbError, Store};

// The tracks, by side, of the release the page of the album `album` shows (the
// one that holds the track `track`, else `chosen`, else the primary release;
// `track` and `chosen` name nothing when empty), each with the rating it shows
// and, on the current track, what playback does with it, with each side's time
// and where its second column starts, and the place of `track` in a single
// list that includes headings and side times, counted from 0, and the group,
// column and row of `track` in the two-column list, where a group's second
// column starts at its `second_column_start`. The four are NULL together when
// the request names no track or the shown release lacks it. A compilation's rows show each
// track's artist. No row for an album the library does not hold or that has no
// releases. `searched` is the list again for the parts that find `track` in it,
// as a step of its own so that SQLite builds it once for them, and not at all
// when the request names no track.
coven::read!(
    AlbumTrackListOf(album: String, chosen: String, track: String) {
        revealed_item_index: Option<u32>,
        revealed_group: Option<u32>,
        revealed_column: Option<u32>,
        revealed_row: Option<u32>,
    }
    record Option<BridgeAlbumTrackList> {
        track_groups: Vec<crate::types::BridgeTrackGroup> =
            crate::reads::album_track_list::track_groups(list, facts, current)?,
        revealed_place: Option<crate::types::BridgeRevealedTrackPlace> =
            crate::reads::album_track_list::revealed_place(
                revealed_item_index,
                revealed_group,
                revealed_column,
                revealed_row,
            )?,
    },
    r#"
    WITH searched AS MATERIALIZED (
        SELECT tracks.groups
        FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
            album: :album, chosen: :chosen, track: :track) AS shown
        JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
          ON ordered.ordered_index = shown.shown_release_index
        JOIN @bae_records::records::release_detail::ReleaseTrackList(
            given: @bae_members::profiles::fragments::OwnTrackRatings) AS tracks
          ON tracks.track_list_release_id = ordered.ordered_id
        WHERE :track <> ''
    )
    SELECT list.*, facts.*, current.*,
           CASE WHEN :track <> '' THEN
               (SELECT held.key + (grouped.value ->> 'heading' IS NOT NULL)
                           + COALESCE((
                               SELECT SUM(json_array_length(earlier.value, '$.tracks')
                                          + (earlier.value ->> 'heading' IS NOT NULL)
                                          + (earlier.value ->> 'displayed_duration_ms' IS NOT NULL))
                               FROM json_each(searched.groups) AS earlier
                               WHERE earlier.key < grouped.key
                           ), 0)
                FROM json_each(searched.groups) AS grouped,
                     json_each(grouped.value, '$.tracks') AS held
                WHERE held.value ->> '$.id' = :track)
           END AS revealed_item_index,
           revealed_group.key AS revealed_group,
           CASE WHEN revealed_track.key >= revealed_group.value ->> 'second_column_start'
                THEN 1
                WHEN revealed_track.key IS NOT NULL THEN 0
           END AS revealed_column,
           revealed_track.key
               - CASE WHEN revealed_track.key >= revealed_group.value ->> 'second_column_start'
                      THEN revealed_group.value ->> 'second_column_start'
                      ELSE 0
                 END AS revealed_row
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
      ON ordered.ordered_index = shown.shown_release_index
    JOIN @bae_records::records::release_detail::ReleaseTrackList(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS list
      ON list.track_list_release_id = ordered.ordered_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = :album
    LEFT JOIN @bae_bridge_shared::reads::current_track::CurrentTrackMark AS current ON 1
    LEFT JOIN searched ON 1
    LEFT JOIN json_each(searched.groups) AS revealed_group
      ON EXISTS (SELECT 1 FROM json_each(revealed_group.value, '$.tracks') AS held
                 WHERE held.value ->> '$.id' = :track)
    LEFT JOIN json_each(revealed_group.value, '$.tracks') AS revealed_track
      ON revealed_track.value ->> '$.id' = :track
"#
);

/// The release's tracks by side, as the page's rows show them, the row of the
/// track `current` names marked with what playback does with it.
pub(crate) fn track_groups(
    list: ReleaseTrackList,
    facts: ReleaseAlbumFacts,
    current: Option<CurrentTrackMark>,
) -> Result<Vec<BridgeTrackGroup>, DbError> {
    let is_compilation = facts.is_compilation();
    Ok(list
        .track_groups()?
        .into_iter()
        .map(|group| BridgeTrackGroup::from_raw(group, is_compilation, current.as_ref()))
        .collect())
}

/// The place that the read gave the requested track, or none when it named no
/// track the shown release holds. The read gives all four numbers or none.
pub(crate) fn revealed_place(
    item_index: Option<u32>,
    group: Option<u32>,
    column: Option<u32>,
    row: Option<u32>,
) -> Result<Option<crate::types::BridgeRevealedTrackPlace>, DbError> {
    match (item_index, group, column, row) {
        (Some(item_index), Some(group), Some(column), Some(row)) => {
            Ok(Some(crate::types::BridgeRevealedTrackPlace { item_index, group, column, row }))
        }
        (None, None, None, None) => Ok(None),
        place => Err(DbError::unreadable("a revealed track's place", place)),
    }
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
