//! The release the album page shows: the one that holds the track the request
//! names, else the one it chose, else the primary release.

use crate::types::{
    BridgeDurationUnits, BridgeFactTerm, BridgeImageRef, BridgePressingFacts, BridgeReleaseName,
    BridgeReleasePlayability,
};
use bae_records::records::release_detail::{
    AlbumPageRelease, DbAlbumPageRelease, ReleaseAlbumFacts,
};
use bae_records::release_storage::ReleaseBandStorage;
use bae_store::{DbError, Store};
use bae_views::album_detail::AlbumDetailRequest;

// What the page of the album `album` shows of the release it shows (the one
// that holds the track `track`, else `chosen`, else the primary release;
// `track` and `chosen` name nothing when empty): its name, the lines about
// its pressing, how many pictures its gallery opens on, whether this device
// can play it and why not, how long it plays and its cover. Its album's year
// decides whether its edition line names its own; no row for an album the
// library does not hold or that has no releases. Each field decodes the
// release's row for itself, which the row's few small documents make cheap.
coven::read!(
    AlbumReleaseOf(album: String, chosen: String, track: String)
    record Option<BridgeRelease> {
        id: String = crate::reads::album_release::id(release)?,
        album_id: String = crate::reads::album_release::album_id(release)?,
        name: crate::types::BridgeReleaseName = crate::reads::album_release::name(release)?,
        edition_terms: Vec<crate::types::BridgeFactTerm> =
            crate::reads::album_release::edition_terms(release, facts)?,
        media_terms: Vec<crate::types::BridgeFactTerm> = crate::reads::album_release::media_terms(release)?,
        pressing_details: Vec<crate::types::BridgeFactTerm> =
            crate::reads::album_release::pressing_details(release)?,
        gallery_item_count: u32 = crate::reads::album_release::gallery_item_count(release)?,
        playability: crate::types::BridgeReleasePlayability =
            crate::reads::album_release::playability(storage)?,
        offers_playback: bool = crate::reads::album_release::offers_playback(storage)?,
        total_duration: Option<crate::types::BridgeDurationUnits> =
            crate::reads::album_release::total_duration(release)?,
        cover: Option<crate::types::BridgeImageRef> = crate::reads::album_release::cover(release)?,
    },
    r#"
    SELECT release.*, facts.*, storage.*
    FROM @bae_records::records::release_detail::ShownReleaseOfAlbum(
        album: :album, chosen: :chosen, track: :track) AS shown
    JOIN @bae_records::records::release_detail::AlbumReleaseOrder(album: :album) AS ordered
      ON ordered.ordered_index = shown.shown_release_index
    JOIN @bae_records::records::release_detail::AlbumPageRelease AS release
      ON release.page_release_id = ordered.ordered_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = :album
    JOIN @bae_records::release_storage::ReleaseBandStorage AS storage
      ON storage.release_id = ordered.ordered_id
"#
);

// Each coven file this device knows, which a test of two devices compares.
#[cfg(test)]
coven::read!(CovenFileIds, "SELECT stored.id FROM coven_files AS stored");

/// Every coven file's id.
#[cfg(test)]
fn coven_file_ids(
) -> bae_store::test_devices::ComparedRead<CovenFileIdsParams, impl std::fmt::Debug> {
    bae_store::test_devices::ComparedRead::new(CovenFileIdsParams {}, |row| row.id)
}

fn decoded(release: AlbumPageRelease) -> Result<DbAlbumPageRelease, DbError> {
    release.decoded()
}

pub(crate) fn id(release: AlbumPageRelease) -> Result<String, DbError> {
    Ok(decoded(release)?.release.id)
}

pub(crate) fn album_id(release: AlbumPageRelease) -> Result<String, DbError> {
    Ok(decoded(release)?.release.album_id)
}

/// What a list of the album's releases calls this release.
pub(crate) fn name(release: AlbumPageRelease) -> Result<BridgeReleaseName, DbError> {
    let shown = decoded(release)?;
    let release = shown.release;
    Ok(bae_records::ReleaseName::of(
        release.release_name.as_deref(),
        release.pressing.typed.year,
        &release.pressing.facts.media,
        shown.release_number,
    )
    .into())
}

/// The release's edition line as the parts a surface joins: its year when it
/// differs from its album's, each label with its catalog numbers, then where
/// it was released.
pub(crate) fn edition_terms(
    release: AlbumPageRelease,
    facts: ReleaseAlbumFacts,
) -> Result<Vec<crate::types::BridgeFactTerm>, DbError> {
    let pressing = decoded(release)?.release.pressing;
    let album_year = facts.year()?;
    let own_year = pressing.typed.year.filter(|year| Some(*year) != album_year);
    let area = BridgePressingFacts::from_core(pressing.facts).area;
    Ok(crate::types::bridge_edition_terms(
        own_year.map(|year| BridgeFactTerm::Year { year }),
        bae_types::pressing::edition_labels(&pressing.typed.labels),
        area,
    ))
}

/// The release's media, worded.
pub(crate) fn media_terms(
    release: AlbumPageRelease,
) -> Result<Vec<crate::types::BridgeFactTerm>, DbError> {
    let facts = BridgePressingFacts::from_core(decoded(release)?.release.pressing.facts);
    Ok(crate::types::bridge_media_terms(facts.media))
}

/// The pressing's details line.
pub(crate) fn pressing_details(
    release: AlbumPageRelease,
) -> Result<Vec<crate::types::BridgeFactTerm>, DbError> {
    let facts = BridgePressingFacts::from_core(decoded(release)?.release.pressing.facts);
    Ok(crate::types::bridge_pressing_details(facts))
}

/// How many pictures the release's gallery opens on: its image files, and its
/// cover when that is none of them.
pub(crate) fn gallery_item_count(release: AlbumPageRelease) -> Result<u32, DbError> {
    let shown = decoded(release)?;
    let own_entry =
        bae_records::cover_is_its_own_entry(shown.cover.as_ref().map(|cover| &cover.source));
    Ok(shown.image_count + u32::from(own_entry))
}

/// Whether this device can play the release now, and why not.
pub(crate) fn playability(
    storage: ReleaseBandStorage,
) -> Result<BridgeReleasePlayability, DbError> {
    Ok(match storage.other_device()? {
        None => BridgeReleasePlayability::Playable,
        Some(device) => BridgeReleasePlayability::OnOtherDevice {
            device: crate::types::BridgeOtherDevice::from_core(device),
        },
    })
}

/// Whether the page offers Play, Shuffle, Play next and Add to queue: exactly
/// when this device can play the release.
pub(crate) fn offers_playback(storage: ReleaseBandStorage) -> Result<bool, DbError> {
    Ok(storage.other_device()?.is_none())
}

/// How long the release's tracks play, as the words it reads in; `None` when
/// no track reports a length.
pub(crate) fn total_duration(
    release: AlbumPageRelease,
) -> Result<Option<crate::types::BridgeDurationUnits>, DbError> {
    Ok(bae_util::duration::DurationUnits::from_millis(decoded(release)?.total_duration_ms)
        .map(BridgeDurationUnits::from_core))
}

/// The release's own cover; `None` when it has none.
pub(crate) fn cover(release: AlbumPageRelease) -> Result<Option<BridgeImageRef>, DbError> {
    let shown = decoded(release)?;
    let version = shown.cover.map(|cover| cover.version);
    Ok(bae_records::cover_ref(&shown.release.id, version))
}

fn params(request: &AlbumDetailRequest) -> AlbumReleaseOfParams {
    AlbumReleaseOfParams {
        album: request.album_id.clone(),
        chosen: request.chosen_release_id.clone().unwrap_or_default(),
        track: request.track_id.clone().unwrap_or_default(),
    }
}

/// Follow the release the page of the album the request names shows, from
/// none. The page moves to another album or release through the request
/// handle.
pub(crate) fn subscribe_album_release(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<AlbumDetailRequest>, Option<BridgeRelease>, DbError> {
    store
        .subscribe_reconfigurable(None::<AlbumDetailRequest>, |request| {
            Ok(coven::Maybe::new(request.clone(), params))
        })
        .process(|_, rows| {
            let release = rows.map(|(_, rows)| AlbumReleaseOfRow::records(rows));
            Ok(release.transpose()?.flatten())
        })
}

/// The release the page of the album `request` names shows, read once.
#[cfg(any(test, feature = "test-utils"))]
pub async fn find_album_release(
    store: &Store,
    request: &AlbumDetailRequest,
) -> Result<Option<BridgeRelease>, DbError> {
    let statement = params(request);
    store
        .read(move |sql| Ok(sql.reads(&statement)?))
        .process(|rows| Ok(AlbumReleaseOfRow::records(rows)?))
        .await
}

#[cfg(test)]
#[path = "album_release_tests.rs"]
mod tests;
