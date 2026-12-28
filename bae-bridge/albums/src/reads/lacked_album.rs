//! The page of an album the library lacks, one live read over what the records domain says
//! of it: what the catalogs list, what bae keeps of the release it read, whether the last
//! read failed and whether the device has a network.

use crate::types::{
    BridgeCoveredTracks, BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork,
    BridgeKeptLackedAlbum, BridgeLackedAlbum, BridgeLackedAlbumContent, BridgeLackedTrack,
    BridgeNameLink, BridgePeopleLine, BridgeTrackRun, BridgeWorksHeading,
};
use bae_bridge_shared::{
    BridgeCreditRole, BridgeDurationClock, BridgeLookupCatalog, BridgePersonLink,
    BridgeReleaseRecord,
};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::{MetadataRef, ReleaseRecord};
use bae_store::{DbError, Store};
use bae_types::credit_role::{CreditSection, CreditedAs};
use bae_types::credits::CreditLine;

// What the page's head and its state read: a row for every id, the album's words null where
// neither the lists nor a kept page have it.
coven::read!(
    LackedAlbumHeadOf(item: String) {
        network_usable: Option<bool>,
        read_failed: bool,
        listed_title: Option<String>,
        listed_year: Option<u32>,
        listed_credit: Option<String>,
        listed_cover: Option<String>,
        kept_title: Option<String>,
        kept_year: Option<i32>,
        discogs_page: Option<String>,
    },
    r#"
    SELECT network.network_usable, failed.read_failed, listed.listed_title,
           listed.listed_year, listed.listed_credit, listed.listed_cover, kept.kept_title,
           kept.kept_year, kept.discogs_page
    FROM @bae_store::network::NetworkUsable AS network
    JOIN @bae_records::records::lacked_album_fragments::LackedAlbumReadFailed(item_key: :item)
         AS failed ON 1
    LEFT JOIN @bae_records::records::lacked_album_fragments::ListedAlbumHead(item_key: :item)
           AS listed ON 1
    LEFT JOIN @bae_records::records::lacked_album_fragments::KeptLackedAlbum(item_key: :item)
           AS kept ON 1
"#
);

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
    },
    r#"
    SELECT credit.credit_track, credit.credit_person_id, credit.credit_person_name,
           credit.credit_name, credit.credit_join, credit.credit_role,
           credit.credit_role_words, credit.credit_qualifiers, credit.credit_section
    FROM @bae_records::records::lacked_album_fragments::KeptLackedAlbumCredit(item_key: :item)
         AS credit
    ORDER BY credit.credit_ordinal
"#
);

coven::read!(
    LackedAlbumWorksOf(item: String) {
        work_track: i64,
        work_key: String,
        work_title: String,
        writer_id: Option<String>,
        writer_name: Option<String>,
    },
    r#"
    SELECT work.work_track, work.work_key, work.work_title, work.writer_id, work.writer_name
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
            let content = match head.kept_title {
                Some(_) => BridgeLackedAlbumContent::Kept {
                    album: kept(head.discogs_page, tracks, credits, works, records)?,
                },
                None if head.read_failed || head.network_usable == Some(false) => {
                    let catalog = BridgeLookupCatalog::from_core(catalog_of(&item));
                    BridgeLackedAlbumContent::Unreachable { credit: head.listed_credit, catalog }
                }
                None => BridgeLackedAlbumContent::Fetching { credit: head.listed_credit },
            };
            let listed_year = head.listed_year.and_then(|year| i32::try_from(year).ok());
            Ok(Some(BridgeLackedAlbum {
                title,
                year: head.kept_year.or(listed_year),
                cover_url: head.listed_cover,
                content,
            }))
        })
}

/// The catalog that lists the album of the item id `item`.
fn catalog_of(item: &str) -> LookupCatalog {
    if item.starts_with("master:") || item.starts_with("release:") {
        LookupCatalog::Discogs
    } else {
        LookupCatalog::MusicBrainz
    }
}

/// What the page shows of the release bae keeps.
fn kept(
    discogs_page: Option<String>,
    tracks: Vec<LackedAlbumTracksOfRow>,
    credits: Vec<LackedAlbumCreditsOfRow>,
    works: Vec<LackedAlbumWorksOfRow>,
    records: Vec<LackedAlbumRecordsOfRow>,
) -> Result<BridgeKeptLackedAlbum, DbError> {
    let artist_line = line(
        credits
            .iter()
            .filter(|credit| credit.credit_track.is_none() && credit.credit_role.is_none()),
    );
    let positions: Vec<String> = tracks
        .iter()
        .map(|track| {
            track.kept_position.clone().unwrap_or_else(|| (track.kept_track + 1).to_string())
        })
        .collect();
    let shown = tracks
        .into_iter()
        .map(|track| {
            let own = line(credits.iter().filter(|credit| {
                credit.credit_track == Some(track.kept_track) && credit.credit_role.is_none()
            }));
            Ok(BridgeLackedTrack {
                medium: u32::try_from(track.kept_medium)
                    .map_err(|_| DbError::unreadable("a track's medium", track.kept_medium))?,
                position: track.kept_position,
                title: track.kept_track_title,
                artist_line: (!own.names.is_empty() && own != artist_line).then_some(own),
                duration: track
                    .kept_duration_ms
                    .and_then(|length| u64::try_from(length).ok())
                    .map(BridgeDurationClock::of_length),
            })
        })
        .collect::<Result<Vec<_>, DbError>>()?;
    let catalogs = records
        .into_iter()
        .map(|record| Ok(BridgeReleaseRecord::from_core(record_of(record)?)))
        .collect::<Result<_, DbError>>()?;
    let discogs_page = discogs_page
        .map(|page| {
            page.parse().map_err(|_| DbError::unreadable("a lacked album's Discogs page", page))
        })
        .transpose()?;
    Ok(BridgeKeptLackedAlbum {
        artist_line,
        catalogs,
        discogs_page,
        tracks: shown,
        sections: sections(&credits, works, &positions)?,
    })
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

/// A person's name linked to their page.
fn name_link(id: &str, name: &str) -> BridgeNameLink {
    let link = BridgePersonLink::Artist { id: id.to_string() };
    BridgeNameLink { name: name.to_string(), link, picture: None }
}

/// The tracks a row covers, of the `count` tracks of positions `positions`; `None` for a
/// row of the whole album.
fn covered(tracks: &[usize], positions: &[String]) -> Option<BridgeCoveredTracks> {
    if tracks.is_empty() || tracks.len() == positions.len() {
        return None;
    }
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for &track in tracks {
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == track => *last = track,
            _ => runs.push((track, track)),
        }
    }
    Some(match runs.as_slice() {
        [(first, last)] if first == last => {
            BridgeCoveredTracks::One { position: positions[*first].clone() }
        }
        _ => BridgeCoveredTracks::Runs {
            runs: runs
                .into_iter()
                .map(|(first, last)| BridgeTrackRun {
                    first: positions[first].clone(),
                    last: positions[last].clone(),
                    count: u32::try_from(last - first + 1).unwrap_or(u32::MAX),
                })
                .collect(),
        },
    })
}

/// The sections of the album's credits and works, in Details' order: musicians, works,
/// production, then the rest.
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
        person: (&'a str, &'a str),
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
        let person = (credit.credit_person_id.as_str(), credit.credit_person_name.as_str());
        let track = credit.credit_track.map(&track_index).transpose()?;
        match held.iter_mut().find(|row| row.role == role && row.person.0 == person.0) {
            // A row of the whole album covers every track.
            Some(row) => match track {
                Some(track) if !row.tracks.is_empty() => row.tracks.push(track),
                _ => row.tracks.clear(),
            },
            None => held.push(Held { section, role, person, tracks: track.into_iter().collect() }),
        }
    }

    // The people who share a role over the same tracks share a row.
    let mut rows: Vec<(&str, BridgeDetailsCredit, Vec<usize>, CreditedAs)> = Vec::new();
    for mut row in held {
        row.tracks.sort_unstable();
        row.tracks.dedup();
        let person = name_link(row.person.0, row.person.1);
        match rows
            .iter_mut()
            .find(|(_, _, tracks, role)| *tracks == row.tracks && *role == row.role)
        {
            Some((_, shared, _, _)) => shared.people.push(person),
            None => {
                let credit = BridgeDetailsCredit {
                    role: BridgeCreditRole::from_core(row.role.clone()),
                    people: vec![person],
                    picture: None,
                    tracks: covered(&row.tracks, positions),
                };
                rows.push((row.section, credit, row.tracks, row.role));
            }
        }
    }
    let mut musicians = Vec::new();
    let mut production = Vec::new();
    let mut other = Vec::new();
    for (section, credit, _, _) in rows {
        match CreditSection::from_key(section) {
            Some(CreditSection::Musicians) => musicians.push(credit),
            Some(CreditSection::Production) => production.push(credit),
            Some(CreditSection::Other) => other.push(credit),
            None => return Err(DbError::unreadable("a role's section", section)),
        }
    }

    // Each work once, in the order the tracks first perform them.
    let mut performed: Vec<(String, String, Vec<usize>, Vec<BridgeNameLink>)> = Vec::new();
    for row in works {
        let track = track_index(row.work_track)?;
        let writer = row.writer_id.zip(row.writer_name);
        let index = match performed.iter().position(|(key, ..)| *key == row.work_key) {
            Some(index) => index,
            None => {
                performed.push((row.work_key, row.work_title, Vec::new(), Vec::new()));
                performed.len() - 1
            }
        };
        let (_, _, tracks, writers) = &mut performed[index];
        if !tracks.contains(&track) {
            tracks.push(track);
        }
        if let Some((id, name)) = writer {
            let link = BridgePersonLink::Artist { id: id.clone() };
            if !writers.iter().any(|writer| writer.link == link) {
                writers.push(name_link(&id, &name));
            }
        }
    }
    let works: Vec<BridgeDetailsWork> = performed
        .into_iter()
        .map(|(key, title, tracks, writers)| BridgeDetailsWork {
            work_id: key.clone(),
            title,
            depth: 0,
            page_work_id: key,
            composers: (!writers.is_empty()).then_some(BridgePeopleLine { people: writers }),
            tracks: covered(&tracks, positions),
        })
        .collect();

    let heading = BridgeWorksHeading::Works;
    Ok([
        (!musicians.is_empty()).then_some(BridgeCreditsSection::Musicians { credits: musicians }),
        (!works.is_empty()).then_some(BridgeCreditsSection::Works { heading, works }),
        (!production.is_empty())
            .then_some(BridgeCreditsSection::Production { credits: production }),
        (!other.is_empty()).then_some(BridgeCreditsSection::Other { credits: other }),
    ]
    .into_iter()
    .flatten()
    .collect())
}

#[cfg(test)]
#[path = "lacked_album_tests.rs"]
mod tests;
