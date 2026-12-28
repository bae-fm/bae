//! An album's Details and a track's Credits, each one live read. The lists of
//! credits and works come from records' fragments, each name with the page
//! the library views give it.

use crate::types::{
    BridgeCopyLine, BridgeCoveredTracks, BridgeCreditsSection, BridgeDetailsCredit,
    BridgeDetailsWork, BridgeFactLine, BridgeNameLink, BridgePeopleLine, BridgeReleaseHead,
    BridgeTrackRun, BridgeWorksHeading,
};
use bae_bridge_shared::{
    BridgeCreditRole, BridgeDurationUnits, BridgePersonLink, BridgeReleaseRecord,
    BridgeSourceAudioSummary, BridgeWorkPage,
};
use bae_records::records::details_rows::{
    details_credits_of_json, details_works_of_json, track_works_of_json, DbNamedPerson,
    DbPersonPage, DbTrackRun,
};
use bae_records::records::release_detail::{DbReleasePressing, ReleasePressing};
use bae_store::{DbError, Store};
use bae_types::credit_role::CreditSection;
use bae_types::mediums::TrackPosition;
use bae_types::pressing::{
    area_term, edition_labels, edition_terms, edition_year, localized, media_terms,
    pressing_details, FactTerm,
};
use bae_util::duration::DurationUnits;

// The Details of the release `release`: what it states of itself beside its
// album's title and credits and the release's credit and work lists; no row
// for a release the library does not hold.
coven::read!(
    ReleaseDetailsOf(release: String) {
        release_id: String,
        album_id: String,
        album_year: Option<i32>,
        album_credits: String,
        cover_version: Option<String>,
        credit_rows: String,
        work_rows: String,
    }
    record Option<BridgeReleaseDetails> {
        album_id,
        title,
        artist_line: bae_bridge_shared::BridgeCreditLine =
            crate::reads::release_details::artist_line(album_credits)?,
        cover: Option<bae_bridge_shared::BridgeImageRef> =
            crate::reads::release_details::cover(release_id, cover_version),
        head: crate::types::BridgeReleaseHead =
            crate::reads::release_details::release_head(stated, album_year)?,
        credit_sections: Vec<crate::types::BridgeCreditsSection> =
            crate::reads::release_details::release_credit_sections(credit_rows, work_rows)?,
    },
    r#"
    SELECT stated.*, stated.pressing_release_id AS release_id, stated.album_id AS album_id,
           stated.cover_version AS cover_version, album.title, album.year AS album_year, detailed.album_credits, sections.credit_rows,
           sections.work_rows
    FROM @bae_records::records::release_detail::ReleasePressing AS stated
    JOIN @bae_records::records::fragments::AlbumRow AS album
      ON album.row_album_id = stated.album_id
    JOIN @bae_records::records::fragments::DetailedAlbum AS detailed
      ON detailed.detailed_album_id = stated.album_id
    JOIN @bae_records::records::work_fragments::ReleaseSections(
        release: :release,
        pages: (SELECT page.person_id, page.page, page.picture
                FROM @bae_records::records::credit_fragments::PeopleOnRelease(
                    release: :release) AS named
                CROSS JOIN @bae_views::person_pages::PersonPages AS page
                        ON page.person_id = named.named_person_id)) AS sections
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
            crate::reads::release_details::track_credit_sections(credit_rows, work_rows)?,
    },
    r#"
    SELECT sections.sections_track_id, sections.sections_track_id AS shown_track_id,
           sections.track_title, sections.shown_place, sections.credit_rows,
           sections.work_rows
    FROM @bae_records::records::work_fragments::TrackSections(
        pages: (SELECT page.person_id, page.page, page.picture
                FROM @bae_records::records::credit_fragments::PeopleOnTrack(
                    track: :track) AS named
                CROSS JOIN @bae_views::person_pages::PersonPages AS page
                        ON page.person_id = named.named_person_id)) AS sections
    WHERE sections.sections_track_id = :track
"#
);

/// The album's credit line, with each name linked.
pub(crate) fn artist_line(credits: String) -> Result<bae_bridge_shared::BridgeCreditLine, DbError> {
    Ok(bae_records::credits::linked_library_line(&bae_records::records::read::credits_from_json(
        &credits,
    )?))
}

/// The release's own cover, if any.
pub(crate) fn cover(
    release: String,
    version: Option<String>,
) -> Option<bae_bridge_shared::BridgeImageRef> {
    bae_records::cover_ref(&release, version)
}

/// The track `track`'s position label on its release, "A1" or its number,
/// from the document of its place.
pub(crate) fn position_text(track: String, place: Option<String>) -> Result<String, DbError> {
    bae_records::records::work_fragments::position_of_place_json(&track, place.as_deref())
        .map(|position| position.text())
}

/// The display lines of one pressing.
pub(crate) fn release_head(
    pressing: ReleasePressing,
    album_year: Option<i32>,
) -> Result<BridgeReleaseHead, DbError> {
    let DbReleasePressing {
        year,
        labels,
        facts,
        duration_ms,
        audio,
        catalogs,
        discogs_notice_page,
    } = pressing.decoded()?;
    let labels = edition_labels(&labels);
    let area = facts.area.map(area_term);
    let phone_edition =
        fact_line(edition_terms(edition_year(year, album_year), labels.clone(), area.clone()));
    let edition = fact_line(edition_terms(None, labels, area));
    let mut medium_terms = media_terms(&facts.media);
    medium_terms.extend(pressing_details(facts.status, facts.packaging, facts.discogs_details));
    let medium = fact_line(medium_terms);
    let length = DurationUnits::from_millis(duration_ms).map(BridgeDurationUnits::from_core);
    Ok(BridgeReleaseHead {
        year: year.or(album_year),
        edition,
        phone_edition,
        copy: (medium.is_some() || length.is_some()).then_some(BridgeCopyLine { medium, length }),
        audio: audio.map(BridgeSourceAudioSummary::from_core),
        catalogs: (!catalogs.is_empty())
            .then(|| catalogs.into_iter().map(BridgeReleaseRecord::from_core).collect()),
        discogs_page: discogs_notice_page,
    })
}

fn fact_line(terms: Vec<FactTerm>) -> Option<BridgeFactLine> {
    (!terms.is_empty())
        .then(|| BridgeFactLine { separator: localized("core.audio.list_separator"), terms })
}

pub(super) fn name_link(person: DbNamedPerson) -> Result<BridgeNameLink, DbError> {
    let picture = bae_records::person_image_ref(&person.person_id, person.picture_version);
    let page = person
        .page
        .ok_or_else(|| DbError::unreadable("a credited person's page", &person.person_id))?;
    let link = match page {
        DbPersonPage::Artist => BridgePersonLink::Artist { id: person.person_id },
        DbPersonPage::Composer => BridgePersonLink::Composer { id: person.person_id },
    };
    Ok(BridgeNameLink { name: person.name, link, picture })
}

fn people_line(people: Vec<DbNamedPerson>) -> Result<Option<BridgePeopleLine>, DbError> {
    if people.is_empty() {
        return Ok(None);
    }
    let people = people.into_iter().map(name_link).collect::<Result<_, _>>()?;
    Ok(Some(BridgePeopleLine { people }))
}

/// The tracks a row covers, from their `runs` and the words `text` gives a position.
pub(super) fn covered_tracks<P>(
    runs: Vec<DbTrackRun<P>>,
    text: impl Fn(&P) -> String,
) -> Option<BridgeCoveredTracks> {
    match runs.as_slice() {
        [] => None,
        [run] if run.count == 1 => Some(BridgeCoveredTracks::One { position: text(&run.first) }),
        _ => Some(BridgeCoveredTracks::Runs {
            runs: runs
                .into_iter()
                .map(|run| BridgeTrackRun {
                    first: text(&run.first),
                    last: text(&run.last),
                    count: run.count,
                })
                .collect(),
        }),
    }
}

/// The sections of a release's Details in display order.
pub(crate) fn release_credit_sections(
    credit_rows: String,
    work_rows: String,
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    let works = details_works_of_json(&work_rows)?
        .into_iter()
        .map(|work| {
            let page_work_id = work.parent_work_id.unwrap_or_else(|| work.work_id.clone());
            Ok(BridgeDetailsWork {
                work_id: work.work_id,
                title: work.title,
                depth: work.depth,
                page: BridgeWorkPage::Held { work_id: page_work_id },
                composers: people_line(work.composers)?,
                tracks: covered_tracks(work.tracks, TrackPosition::text),
            })
        })
        .collect::<Result<_, DbError>>()?;
    credit_sections(&credit_rows, works, BridgeWorksHeading::Works, false)
}

/// The sections of a track's Credits in display order.
pub(crate) fn track_credit_sections(
    credit_rows: String,
    work_rows: String,
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    let works = track_works_of_json(&work_rows)?;
    let heading =
        if works.len() == 1 { BridgeWorksHeading::Work } else { BridgeWorksHeading::Works };
    let works = works
        .into_iter()
        .map(|work| {
            Ok(BridgeDetailsWork {
                page: BridgeWorkPage::Held { work_id: work.work_id.clone() },
                work_id: work.work_id,
                title: work.title,
                depth: 0,
                composers: people_line(work.composers)?,
                tracks: None,
            })
        })
        .collect::<Result<_, DbError>>()?;
    credit_sections(&credit_rows, works, heading, true)
}

fn credit_sections(
    credit_rows: &str,
    works: Vec<BridgeDetailsWork>,
    heading: BridgeWorksHeading,
    works_first: bool,
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    let mut credits = Vec::new();
    for row in details_credits_of_json(credit_rows)? {
        let tracks = covered_tracks(row.runs(), TrackPosition::text);
        let people: Vec<BridgeNameLink> =
            row.people.into_iter().map(name_link).collect::<Result<_, _>>()?;
        let picture = people.iter().find_map(|person| person.picture.clone());
        let role = BridgeCreditRole::from_core(row.role);
        credits.push((row.section, BridgeDetailsCredit { role, people, picture, tracks }));
    }
    Ok(sections_of(credits, works, heading, works_first))
}

/// The sections of `credits`, each in its own section, and of `works`, in display order:
/// musicians, works (before the musicians where `works_first`), production, then the
/// rest.
pub(super) fn sections_of(
    credits: Vec<(CreditSection, BridgeDetailsCredit)>,
    works: Vec<BridgeDetailsWork>,
    heading: BridgeWorksHeading,
    works_first: bool,
) -> Vec<BridgeCreditsSection> {
    let mut musicians = Vec::new();
    let mut production = Vec::new();
    let mut other = Vec::new();
    for (section, credit) in credits {
        match section {
            CreditSection::Musicians => musicians.push(credit),
            CreditSection::Production => production.push(credit),
            CreditSection::Other => other.push(credit),
        }
    }
    let musicians =
        (!musicians.is_empty()).then_some(BridgeCreditsSection::Musicians { credits: musicians });
    let works = (!works.is_empty()).then_some(BridgeCreditsSection::Works { heading, works });
    let first = if works_first { [works, musicians] } else { [musicians, works] };
    first
        .into_iter()
        .chain([
            (!production.is_empty())
                .then_some(BridgeCreditsSection::Production { credits: production }),
            (!other.is_empty()).then_some(BridgeCreditsSection::Other { credits: other }),
        ])
        .flatten()
        .collect()
}

/// Follow the Details of the release the request names, from none.
pub(crate) fn subscribe_release_details(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeReleaseDetails>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |release_id| {
            Ok(coven::Maybe::new(release_id.clone(), |release| ReleaseDetailsOfParams {
                release: release.clone(),
            }))
        })
        .process(|_, rows| {
            let details = rows.map(|(_, rows)| ReleaseDetailsOfRow::records(rows));
            Ok(details.transpose()?.flatten())
        })
}

/// Follow the Credits of the track the request names, from none.
pub(crate) fn subscribe_track_credits(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeTrackCredits>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |track_id| {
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
