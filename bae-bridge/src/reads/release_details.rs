//! An album's Details and a track's Credits, each one live read. The lists of
//! credits and works come from records' fragments, each name with the page
//! the library views give it.

use bae_store::{DbError, Store};

// What the Details of a release say of the release itself: its pressing, how
// long its tracks play, the audio of its files, its catalogs and its cover.
coven::fragment!(
    StatedRelease {
        year: Option<i32>,
        labels: String,
        media: String,
        discogs_details: String,
        total_duration: i64,
        audio_summary: Option<String>,
        records: String,
        cover_version: Option<String>,
    },
    r#"
    SELECT pressing.pressing_release_id, pressing.album_id, pressing.year, pressing.country,
           pressing.region, pressing.status, pressing.packaging, pressing.labels, pressing.media,
           pressing.discogs_details, pressing.total_duration, pressing.audio_summary,
           pressing.records, pressing.version AS cover_version
    FROM @bae_records::records::release_detail::ReleasePressing AS pressing
"#
);

// The Details of the release `release`: what it states of itself beside its
// album's title and credits and the release's credit and work lists; no row
// for a release the library does not hold.
coven::read!(
    ReleaseDetailsOf(release: String) {
        album_year: Option<i32>,
        album_credits: Option<String>,
        credit_rows: String,
        work_rows: String,
    }
    record Option<BridgeReleaseDetails> {
        release_id = stated.pressing_release_id,
        album_id = stated.album_id,
        title,
        artist_line: crate::types::BridgeCreditLine =
            crate::reads::release_details::artist_line(release_album_id, album_credits)?,
        cover: Option<crate::types::BridgeImageRef> =
            crate::reads::release_details::cover(stated),
        head: crate::types::BridgeReleaseHead =
            crate::types::release_head(stated, album_year)?,
        release_sections: Vec<crate::types::BridgeReleaseSection> =
            crate::types::release_fact_sections(stated, album_year)?,
        credit_sections: Vec<crate::types::BridgeCreditsSection> =
            crate::types::release_credit_sections(credit_rows, work_rows)?,
    },
    r#"
    SELECT stated.*, album.row_album_id AS release_album_id, album.title,
           album.year AS album_year, detailed.album_credits, sections.credit_rows,
           sections.work_rows
    FROM @crate::reads::release_details::StatedRelease AS stated
    JOIN @bae_records::records::fragments::AlbumRow AS album
      ON album.row_album_id = stated.album_id
    JOIN @bae_records::records::fragments::DetailedAlbum AS detailed
      ON detailed.detailed_album_id = stated.album_id
    JOIN @bae_records::records::work_fragments::ReleaseSections(
        release: :release,
        pages: (SELECT page.person_id, page.page, page.picture
                FROM @bae_views::person_pages::PersonPages AS page)) AS sections
      ON sections.sections_release_id = stated.pressing_release_id
    WHERE stated.pressing_release_id = :release
"#
);

// The Credits of the track `track`: its title, where it sits on its release and
// its works and credits; no row for a track the library does not hold.
coven::read!(
    TrackCreditsOf(track: String) {
        shown_place: Option<String>,
        credit_rows: String,
        work_rows: String,
    }
    record Option<BridgeTrackCredits> {
        track_id = sections_track_id,
        title = track_title,
        position_text: String =
            crate::reads::release_details::position_text(shown_track_id, shown_place)?,
        sections: Vec<crate::types::BridgeCreditsSection> =
            crate::types::track_credit_sections(credit_rows, work_rows)?,
    },
    r#"
    SELECT sections.sections_track_id, sections.sections_track_id AS shown_track_id,
           sections.track_title, sections.shown_place, sections.credit_rows,
           sections.work_rows
    FROM @bae_records::records::work_fragments::TrackSections(
        pages: (SELECT page.person_id, page.page, page.picture
                FROM @bae_views::person_pages::PersonPages AS page)) AS sections
    WHERE sections.sections_track_id = :track
"#
);

/// The album `album`'s credit line, with each name linked, from the document of
/// its credits.
pub(crate) fn artist_line(
    album: String,
    credits: Option<String>,
) -> Result<crate::types::BridgeCreditLine, DbError> {
    let credits = credits.ok_or_else(|| {
        DbError::unreadable(format!("the credits of album {album}"), None::<String>)
    })?;
    Ok(bae_records::credits::linked_library_line(&bae_records::records::read::credits_from_json(
        &credits,
    )?))
}

/// The release's own cover; `None` when it has none.
pub(crate) fn cover(stated: StatedRelease) -> Option<crate::types::BridgeImageRef> {
    bae_records::cover_ref(&stated.pressing_release_id, stated.cover_version)
}

/// The track `track`'s position label on its release, "A1" or its number,
/// from the document of its place.
pub(crate) fn position_text(track: String, place: Option<String>) -> Result<String, DbError> {
    bae_records::records::work_fragments::position_of_place_json(&track, place.as_deref())
        .map(|position| position.text())
}

/// Follow the Details of the release `initial` names, or none.
pub(crate) fn subscribe_release_details(
    store: &Store,
    initial: Option<String>,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeReleaseDetails>, DbError> {
    store
        .subscribe_reconfigurable(initial, |release_id| {
            Ok(coven::Maybe::new(release_id.clone(), |release| ReleaseDetailsOfParams {
                release: release.clone(),
            }))
        })
        .process(|_, rows| {
            let details = rows.map(|(_, rows)| ReleaseDetailsOfRow::records(rows));
            Ok(details.transpose()?.flatten())
        })
}

/// Follow the Credits of the track `initial` names, or none.
pub(crate) fn subscribe_track_credits(
    store: &Store,
    initial: Option<String>,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeTrackCredits>, DbError> {
    store
        .subscribe_reconfigurable(initial, |track_id| {
            Ok(coven::Maybe::new(track_id.clone(), |track| TrackCreditsOfParams {
                track: track.clone(),
            }))
        })
        .process(|_, rows| {
            let credits = rows.map(|(_, rows)| TrackCreditsOfRow::records(rows));
            Ok(credits.transpose()?.flatten())
        })
}

#[cfg(test)]
#[path = "release_details_tests.rs"]
mod tests;
