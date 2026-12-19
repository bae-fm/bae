//! The releases of an album as its page's release picker lists them.

use crate::types::BridgeAlbumDetailRequest;
use bae_store::{DbError, Store};
use bae_views::album_detail::ReleaseName;

// The release that holds the track playback names, while it names one.
coven::fragment!(
    CurrentTrackRelease { current_release_id: sql },
    r#"
    SELECT track.release_id AS current_release_id
    FROM @bae_bridge_shared::reads::current_track::CurrentTrackMark AS current
    JOIN @bae_records::records::browse_fragments::TrackRecord AS track
      ON track.track_id = current.current_track_id
"#
);

// A release as the album's release picker lists it: its id, the name the
// person gave it, its year, its media and its number in its album, which name
// it where it has no name, and whether it holds the track playback names.
coven::fragment!(
    ListedReleaseChoice {
        media: json<Vec<bae_types::pressing::MediaCount>>,
        release_number: Option<i64>,
        holds_current_track: bool,
    },
    r#"
    SELECT choice.choice_release_id, choice.release_name, choice.year, choice.media,
           choice.release_number,
           EXISTS (
               SELECT 1
               FROM @crate::reads::album_release_choices::CurrentTrackRelease AS playing
               WHERE playing.current_release_id = choice.choice_release_id
           ) AS holds_current_track
    FROM @bae_records::records::release_detail::ReleaseChoice AS choice
"#
);

// What the release picker of the album `album` shows once: the place of the
// release its page shows (the one that holds the track `track`, else `chosen`,
// else the primary release; `track` and `chosen` name nothing when empty),
// whether that release is not the primary one, which is first, and whether
// the album has more than one release to choose among.
coven::fragment!(
    ReleaseChoicesHead(album: String, chosen: String, track: String) {
        shown_release_index: i64,
        shown_release_can_become_primary: bool,
        shows_release_choices: bool,
    },
    r#"
    SELECT shown.shown_release_index,
           shown.shown_release_index > 0 AS shown_release_can_become_primary,
           counted.shows_release_choices
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseCount(album: :album) AS counted ON 1
"#
);

// The releases of the album `album` as its release picker lists them, in the
// album's order, with what the picker shows once (`ReleaseChoicesHead`); no
// row for an album the library does not hold or that has no releases. The
// shown release's place is the place of one of the rows, since both come from
// the album's order.
coven::read!(
    AlbumReleaseChoicesOf(album: String, chosen: String, track: String)
    record Option<BridgeAlbumReleaseChoices> {
        releases: Vec<BridgeReleaseChoice> {
            id = choice.choice_release_id,
            name: crate::types::BridgeReleaseName =
                crate::reads::album_release_choices::release_choice_name(
                    choice.choice_release_id, choice.release_name, choice.year, choice.media,
                    choice.release_number
                )?,
            holds_current_track = choice.holds_current_track,
        },
        shown_release_index: u32 = checked head.shown_release_index,
        shown_release_can_become_primary = head.shown_release_can_become_primary,
        shows_release_choices = head.shows_release_choices,
    },
    r#"
    SELECT choice.*, head.*
    FROM @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
    JOIN @crate::reads::album_release_choices::ListedReleaseChoice AS choice
      ON choice.choice_release_id = ordered.ordered_id
    JOIN @crate::reads::album_release_choices::ReleaseChoicesHead(
        album: :album, chosen: :chosen, track: :track) AS head ON 1
    ORDER BY ordered.ordered_index
"#
);

/// What the release picker calls the release `release_id`: the name the person
/// gave it, else its year and media, else its number in its album, which every
/// release has.
pub(crate) fn release_choice_name(
    release_id: String,
    release_name: Option<String>,
    year: Option<i64>,
    media: Vec<bae_types::pressing::MediaCount>,
    release_number: Option<i64>,
) -> Result<crate::types::BridgeReleaseName, DbError> {
    let year = bae_records::records::browse_fragments::release_year(year)?;
    let release_number =
        bae_records::records::browse_fragments::release_number(&release_id, release_number)?;
    Ok(ReleaseName::of(release_name.as_deref(), year, &media, release_number).into())
}

fn params(request: &BridgeAlbumDetailRequest) -> AlbumReleaseChoicesOfParams {
    AlbumReleaseChoicesOfParams {
        album: request.album_id.clone(),
        chosen: request.chosen_release_id.clone().unwrap_or_default(),
        track: request.track_id.clone().unwrap_or_default(),
    }
}

/// Follow the release choices of the album the request names, from none,
/// showing the release the request chose. The page moves to another album or
/// release through the request handle.
pub(crate) fn subscribe_album_release_choices(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgeAlbumDetailRequest>,
    Option<BridgeAlbumReleaseChoices>,
    DbError,
> {
    store
        .subscribe_reconfigurable(None::<BridgeAlbumDetailRequest>, |request| {
            Ok(coven::Maybe::new(request.clone(), params))
        })
        .process(|_, rows| {
            let records = rows.map(|(_, rows)| AlbumReleaseChoicesOfRow::records(rows));
            Ok(records.transpose()?.flatten())
        })
}

/// The release choices of the album `request` names, read once. `None` for an
/// unknown album, or one with no releases.
#[cfg(test)]
pub async fn find_album_release_choices(
    store: &Store,
    request: &BridgeAlbumDetailRequest,
) -> Result<Option<BridgeAlbumReleaseChoices>, DbError> {
    let statement = params(request);
    store
        .read(move |sql| Ok(sql.reads(&statement)?))
        .process(|rows| Ok(AlbumReleaseChoicesOfRow::records(rows)?))
        .await
}

#[cfg(test)]
#[path = "album_release_choices_tests.rs"]
mod tests;
