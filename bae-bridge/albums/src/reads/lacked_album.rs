//! The page of an album the library lacks, one live read over what the records domain says
//! of it: what the catalogs list, what bae keeps of the release it read, whether the last
//! read failed and whether the device has a network.

use super::release_details::{covered_tracks, sections_of};
use crate::types::{
    BridgeCoveredTracks, BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork,
    BridgeKeptLackedAlbum, BridgeLackedAlbum, BridgeLackedAlbumContent, BridgeLackedTrack,
    BridgeLackedTrackGroup, BridgeNameLink, BridgePeopleLine, BridgeWorksHeading,
};
use bae_bridge_shared::{
    BridgeCreditRole, BridgeDurationClock, BridgeLackedFailure, BridgeReleaseRecord,
    BridgeSideHeading, BridgeWorkPage,
};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::records::{MetadataRef, ReleaseRecord};
use bae_records::records::details_rows::{runs_of, DbNamedPerson, DbPersonPage};
use bae_records::LackedFailure;
use bae_store::{DbError, Store};
use bae_types::credit_role::{CreditSection, CreditedAs};
use bae_types::credits::CreditLine;

// What the page's head and its state read: a row for every id, the album's words null where
// neither the lists nor a kept page have it.
coven::read!(
    LackedAlbumHeadOf(item: String) {
        network_usable: Option<bool>,
        failure: Option<String>,
        failed_catalog: Option<String>,
        held_album: Option<String>,
        listed_title: Option<String>,
        listed_year: Option<u32>,
        listed_credit: Option<String>,
        listed_cover: Option<String>,
        kept_title: Option<String>,
        kept_year: Option<i32>,
        discogs_page: Option<String>,
    },
    r#"
    SELECT network.network_usable, failed.failure, failed.failed_catalog, held.held_album,
           listed.listed_title, listed.listed_year, listed.listed_credit, listed.listed_cover,
           kept.kept_title, kept.kept_year, kept.discogs_page
    FROM @bae_store::network::NetworkUsable AS network
    JOIN @bae_records::records::lacked_album_fragments::LackedAlbumReadFailure(item_key: :item)
         AS failed ON 1
    JOIN @bae_records::records::lacked_album_fragments::LackedAlbumHeld(item_key: :item)
         AS held ON 1
    LEFT JOIN @bae_records::records::lacked_album_fragments::ListedAlbumHead(item_key: :item)
           AS listed ON 1
    LEFT JOIN @bae_records::records::lacked_album_fragments::KeptLackedAlbum(item_key: :item)
           AS kept ON 1
"#
);

// The title of the lacked album's page: the kept page's, else the lists'.
coven::read!(
    LackedAlbumTitleOf(item: String) { title: Option<String> },
    r#"
    SELECT COALESCE(kept.kept_title, listed.listed_title) AS title
    FROM (SELECT 1) AS asked
    LEFT JOIN @bae_records::records::lacked_album_fragments::ListedAlbumHead(item_key: :item)
           AS listed ON 1
    LEFT JOIN @bae_records::records::lacked_album_fragments::KeptLackedAlbum(item_key: :item)
           AS kept ON 1
"#
);

/// Follow the title of the lacked album the request names, from none. Following it says
/// nothing of the page being open.
pub(crate) fn subscribe_lacked_album_title(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<String>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |item| {
            Ok(coven::Maybe::new(item.clone(), |item| LackedAlbumTitleOfParams {
                item: item.clone(),
            }))
        })
        .process(|_, rows| {
            Ok(rows.and_then(|(_, rows)| rows.into_iter().next()).and_then(|row| row.title))
        })
}

coven::read!(
    LackedAlbumTracksOf(item: String) {
        kept_track: i64,
        kept_medium: i64,
        kept_position: Option<String>,
        kept_track_title: String,
        kept_duration_ms: Option<i64>,
    },
    r#"
    SELECT track.kept_track, track.kept_medium, track.kept_position, track.kept_track_title,
           track.kept_duration_ms
    FROM @bae_records::records::lacked_album_fragments::KeptLackedAlbumTrack(item_key: :item)
         AS track
    ORDER BY track.kept_track
"#
);

coven::read!(
    LackedAlbumCreditsOf(item: String) {
        credit_track: Option<i64>,
        credit_person_id: String,
        credit_person_name: String,
        credit_name: Option<String>,
        credit_join: Option<String>,
        credit_role: Option<String>,
        credit_role_words: Option<String>,
        credit_qualifiers: Option<String>,
        credit_section: Option<String>,
        credit_page: String,
        credit_picture: Option<String>,
    },
    r#"
    SELECT credit.credit_track, credit.credit_person_id, credit.credit_person_name,
           credit.credit_name, credit.credit_join, credit.credit_role,
           credit.credit_role_words, credit.credit_qualifiers, credit.credit_section,
           page.page AS credit_page, page.picture AS credit_picture
    FROM @bae_records::records::lacked_album_fragments::KeptLackedAlbumCredit(item_key: :item)
         AS credit
    JOIN @bae_views::person_pages::PersonPages AS page
      ON page.person_id = credit.credit_person_id
    ORDER BY credit.credit_ordinal
"#
);

// Each writer's page is looked up beside its row: under a left join, SQLite builds the pages
// of every artist of the library to find these.
coven::read!(
    LackedAlbumWorksOf(item: String) {
        work_track: i64,
        work_key: String,
        work_title: String,
        writer_id: Option<String>,
        writer_name: Option<String>,
        writer_page: Option<String>,
        writer_picture: Option<String>,
        work_held: Option<String>,
    },
    r#"
    SELECT work.work_track, work.work_key, work.work_title, work.writer_id, work.writer_name,
           (SELECT page.page FROM @bae_views::person_pages::PersonPages AS page
            WHERE page.person_id = work.writer_id) AS writer_page,
           (SELECT page.picture FROM @bae_views::person_pages::PersonPages AS page
            WHERE page.person_id = work.writer_id) AS writer_picture,
           work.work_held
    FROM @bae_records::records::lacked_album_fragments::KeptLackedAlbumWork(item_key: :item)
         AS work
    ORDER BY work.work_track, work.work_position, work.writer_position
"#
);

coven::read!(
    LackedAlbumRecordsOf(item: String) {
        record_catalog: String,
        record_key: String,
        record_album_key: Option<String>,
        record_kind: String,
    },
    r#"
    SELECT record.record_catalog, record.record_key, record.record_album_key,
           record.record_kind
    FROM @bae_records::records::lacked_album_fragments::KeptLackedAlbumRecord(item_key: :item)
         AS record
    ORDER BY record.record_catalog DESC
"#
);

/// Follow the page of the lacked album the request names, from none.
pub(crate) fn subscribe_lacked_album(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeLackedAlbum>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |item| {
            Ok(coven::Maybe::new(item.clone(), |item| {
                coven::Both(
                    LackedAlbumHeadOfParams { item: item.clone() },
                    coven::Both(
                        coven::Both(
                            LackedAlbumTracksOfParams { item: item.clone() },
                            LackedAlbumCreditsOfParams { item: item.clone() },
                        ),
                        coven::Both(
                            LackedAlbumWorksOfParams { item: item.clone() },
                            LackedAlbumRecordsOfParams { item: item.clone() },
                        ),
                    ),
                )
            }))
        })
        .process(|_, rows| {
            let Some((item, (head, ((tracks, credits), (works, records))))) = rows else {
                return Ok(None);
            };
            let Some(head) = head.into_iter().next() else { return Ok(None) };
            let Some(title) = head.kept_title.clone().or(head.listed_title.clone()) else {
                return Ok(None);
            };
            let records = match head.kept_title {
                Some(_) => records.into_iter().map(record_of).collect::<Result<_, DbError>>()?,
                None => vec![listed_record(&item)],
            };
            let content = match head.kept_title {
                Some(_) => BridgeLackedAlbumContent::Kept {
                    album: kept(head.discogs_page, tracks, credits, works)?,
                },
                None if head.failure.is_some() || head.network_usable == Some(false) => {
                    let (failure, catalog) =
                        unread(&item, head.failure.as_deref(), head.failed_catalog.as_deref())?;
                    BridgeLackedAlbumContent::Unread {
                        credit: head.listed_credit,
                        catalog: catalog.display_name().to_string(),
                        failure: BridgeLackedFailure::from_core(failure),
                    }
                }
                None => BridgeLackedAlbumContent::Fetching { credit: head.listed_credit },
            };
            let listed_year = head.listed_year.and_then(|year| i32::try_from(year).ok());
            Ok(Some(BridgeLackedAlbum {
                title,
                year: head.kept_year.or(listed_year),
                cover_url: head.listed_cover,
                catalogs: records.into_iter().map(BridgeReleaseRecord::from_core).collect(),
                held_album_id: head.held_album,
                content,
            }))
        })
}

/// Why the page of the item id `item` is unread, and the catalog that failed it: what
/// the last read's failure states, or, on a device with no network, that the catalog that
/// lists it cannot be reached.
fn unread(
    item: &str,
    failure: Option<&str>,
    catalog: Option<&str>,
) -> Result<(LackedFailure, Catalog), DbError> {
    let (Some(failure), Some(catalog)) = (failure, catalog) else {
        return Ok((LackedFailure::MayPass, ListedAlbumKey::of(item).catalog().catalog()));
    };
    let catalog = catalog
        .parse()
        .map_err(|reason: String| DbError::unreadable("a lacked album's failed catalog", reason))?;
    Ok((LackedFailure::from_column(failure)?, catalog))
}

/// A work that the album's tracks perform, as its row gathers it.
struct PerformedWork {
    /// MusicBrainz's id of the work.
    key: String,
    /// The page its row opens.
    page: BridgeWorkPage,
    title: String,
    tracks: Vec<usize>,
    writers: Vec<BridgeNameLink>,
}

/// What the page shows of the release bae keeps.
fn kept(
    discogs_page: Option<String>,
    tracks: Vec<LackedAlbumTracksOfRow>,
    credits: Vec<LackedAlbumCreditsOfRow>,
    works: Vec<LackedAlbumWorksOfRow>,
) -> Result<BridgeKeptLackedAlbum, DbError> {
    let artist_line = line(
        credits
            .iter()
            .filter(|credit| credit.credit_track.is_none() && credit.credit_role.is_none()),
    );
    // The tracks arrive in playing order, so each medium's tracks arrive together.
    let mut positions: Vec<String> = Vec::with_capacity(tracks.len());
    let mut mediums: Vec<(i64, Vec<BridgeLackedTrack>)> = Vec::new();
    for track in tracks {
        let own = line(credits.iter().filter(|credit| {
            credit.credit_track == Some(track.kept_track) && credit.credit_role.is_none()
        }));
        if mediums.last().is_none_or(|(medium, _)| *medium != track.kept_medium) {
            mediums.push((track.kept_medium, Vec::new()));
        }
        let Some((_, on_medium)) = mediums.last_mut() else {
            return Err(DbError::unreadable("a track's medium", track.kept_medium));
        };
        let position = track.kept_position.unwrap_or_else(|| (on_medium.len() + 1).to_string());
        positions.push(position.clone());
        on_medium.push(BridgeLackedTrack {
            position,
            title: track.kept_track_title,
            artist_line: (!own.names.is_empty() && own != artist_line).then_some(own),
            duration: track
                .kept_duration_ms
                .and_then(|length| u64::try_from(length).ok())
                .map(BridgeDurationClock::of_length),
        });
    }
    let heads_discs = mediums.len() > 1;
    let track_groups = (1..)
        .zip(mediums)
        .map(|(disc, (_, tracks))| BridgeLackedTrackGroup {
            heading: heads_discs.then_some(BridgeSideHeading::Disc { disc }),
            second_column_start: bae_records::records::second_column_start(tracks.len()),
            tracks,
        })
        .collect();
    let discogs_page = discogs_page
        .map(|page| {
            page.parse().map_err(|error: url::ParseError| {
                DbError::unreadable("a lacked album's Discogs page", format!("{page}: {error}"))
            })
        })
        .transpose()?;
    Ok(BridgeKeptLackedAlbum {
        artist_line,
        discogs_page,
        track_groups,
        sections: sections(&credits, works, &positions)?,
    })
}

/// The record that the item id `item` names in the catalog that lists it.
fn listed_record(item: &str) -> ReleaseRecord {
    let described = |catalog, key| MetadataRef::stored(catalog, key);
    match ListedAlbumKey::of(item) {
        ListedAlbumKey::ReleaseGroup(group) => {
            ReleaseRecord::album(&described(Catalog::MusicBrainz, group))
        }
        ListedAlbumKey::DiscogsMaster(master) => {
            ReleaseRecord::album(&described(Catalog::Discogs, master))
        }
        ListedAlbumKey::DiscogsRelease(release) => {
            ReleaseRecord::stored(&described(Catalog::Discogs, release), None)
        }
    }
}

/// The artist line of `credits`, in their order.
fn line<'a>(credits: impl Iterator<Item = &'a LackedAlbumCreditsOfRow>) -> CreditLine {
    CreditLine::from_linked(credits.map(|credit| {
        (
            credit.credit_name.as_deref().unwrap_or(&credit.credit_person_name),
            credit.credit_join.as_deref(),
            Some(credit.credit_person_id.as_str()),
        )
    }))
}

fn record_of(record: LackedAlbumRecordsOfRow) -> Result<ReleaseRecord, DbError> {
    let catalog: Catalog = record
        .record_catalog
        .parse()
        .map_err(|reason: String| DbError::unreadable("a lacked album's record", reason))?;
    let described = MetadataRef::stored(catalog, record.record_key);
    Ok(match record.record_kind.as_str() {
        "pressing" => ReleaseRecord::stored(&described, record.record_album_key),
        _ => ReleaseRecord::album(&described),
    })
}

/// A person's name linked to the page `page` names, with their main picture, as Details
/// links a release's.
pub(super) fn name_link(
    id: String,
    name: String,
    page: &str,
    picture_version: Option<String>,
) -> Result<BridgeNameLink, DbError> {
    let page = match page {
        "artist" => DbPersonPage::Artist,
        "composer" => DbPersonPage::Composer,
        _ => return Err(DbError::unreadable("a person's page", page)),
    };
    let person = DbNamedPerson { person_id: id, name, page: Some(page), picture_version };
    super::release_details::name_link(person)
}

/// The tracks a row covers, of the tracks of positions `positions`; `None` for a row of
/// the whole album.
fn covered(tracks: &[usize], positions: &[String]) -> Option<BridgeCoveredTracks> {
    if tracks.len() == positions.len() {
        return None;
    }
    let places = tracks.iter().map(|&track| (track as u32, positions[track].as_str()));
    covered_tracks(runs_of(places), |position| position.to_string())
}

/// The sections of the album's credits and works, as Details shows a release's.
fn sections(
    credits: &[LackedAlbumCreditsOfRow],
    works: Vec<LackedAlbumWorksOfRow>,
    positions: &[String],
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    let track_index = |track: i64| {
        usize::try_from(track)
            .ok()
            .filter(|index| *index < positions.len())
            .ok_or_else(|| DbError::unreadable("a lacked album's track", track))
    };

    // Each person's role, with the tracks they hold it on.
    struct Held<'a> {
        section: &'a str,
        role: CreditedAs,
        person: &'a LackedAlbumCreditsOfRow,
        tracks: Vec<usize>,
    }
    let mut held: Vec<Held<'_>> = Vec::new();
    for credit in credits {
        let (Some(role), Some(section), Some(qualifiers)) =
            (&credit.credit_role, &credit.credit_section, &credit.credit_qualifiers)
        else {
            continue;
        };
        let role = CreditedAs::from_columns(role, credit.credit_role_words.clone(), qualifiers)
            .map_err(|error| DbError::unreadable("a lacked album's role", error.to_string()))?;
        let track = credit.credit_track.map(&track_index).transpose()?;
        match held
            .iter_mut()
            .find(|row| row.role == role && row.person.credit_person_id == credit.credit_person_id)
        {
            // A row of the whole album covers every track.
            Some(row) => match track {
                Some(track) if !row.tracks.is_empty() => row.tracks.push(track),
                _ => row.tracks.clear(),
            },
            None => held.push(Held {
                section,
                role,
                person: credit,
                tracks: track.into_iter().collect(),
            }),
        }
    }

    // The people who share a role over the same tracks share a row.
    let mut rows: Vec<(&str, BridgeDetailsCredit, Vec<usize>, CreditedAs)> = Vec::new();
    for mut row in held {
        row.tracks.sort_unstable();
        row.tracks.dedup();
        let person = name_link(
            row.person.credit_person_id.clone(),
            row.person.credit_person_name.clone(),
            &row.person.credit_page,
            row.person.credit_picture.clone(),
        )?;
        match rows
            .iter_mut()
            .find(|(_, _, tracks, role)| *tracks == row.tracks && *role == row.role)
        {
            Some((_, shared, _, _)) => {
                shared.picture = shared.picture.take().or_else(|| person.picture.clone());
                shared.people.push(person);
            }
            None => {
                let credit = BridgeDetailsCredit {
                    role: BridgeCreditRole::from_core(row.role.clone()),
                    picture: person.picture.clone(),
                    people: vec![person],
                    tracks: covered(&row.tracks, positions),
                };
                rows.push((row.section, credit, row.tracks, row.role));
            }
        }
    }
    let credits = rows
        .into_iter()
        .map(|(section, credit, _, _)| {
            let section = CreditSection::from_key(section)
                .ok_or_else(|| DbError::unreadable("a role's section", section))?;
            Ok((section, credit))
        })
        .collect::<Result<Vec<_>, DbError>>()?;

    // Each work once, in the order the tracks first perform them.
    let mut performed: Vec<PerformedWork> = Vec::new();
    for row in works {
        let track = track_index(row.work_track)?;
        let writer = match (row.writer_id, row.writer_name, row.writer_page) {
            (Some(id), Some(name), Some(page)) => {
                Some(name_link(id, name, &page, row.writer_picture)?)
            }
            _ => None,
        };
        let index = match performed.iter().position(|work| work.key == row.work_key) {
            Some(index) => index,
            None => {
                performed.push(PerformedWork {
                    page: match row.work_held {
                        Some(work_id) => BridgeWorkPage::Held { work_id },
                        None => BridgeWorkPage::Lacked { work_key: row.work_key.clone() },
                    },
                    key: row.work_key,
                    title: row.work_title,
                    tracks: Vec::new(),
                    writers: Vec::new(),
                });
                performed.len() - 1
            }
        };
        let PerformedWork { tracks, writers, .. } = &mut performed[index];
        if !tracks.contains(&track) {
            tracks.push(track);
        }
        if let Some(person) = writer {
            if !writers.iter().any(|writer: &BridgeNameLink| writer.link == person.link) {
                writers.push(person);
            }
        }
    }
    let works: Vec<BridgeDetailsWork> = performed
        .into_iter()
        .map(|PerformedWork { key, page, title, tracks, writers }| BridgeDetailsWork {
            work_id: key,
            title,
            depth: 0,
            page,
            composers: (!writers.is_empty()).then_some(BridgePeopleLine { people: writers }),
            tracks: covered(&tracks, positions),
        })
        .collect();

    Ok(sections_of(credits, works, BridgeWorksHeading::Works, false))
}

#[cfg(test)]
#[path = "lacked_album_tests.rs"]
mod tests;
