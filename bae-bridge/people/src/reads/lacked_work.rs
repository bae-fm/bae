//! The page of a work the library lacks, one live read over what the records domain says of
//! it: the title the lists give it, what bae keeps of it, whether the last read failed and
//! whether the device has a network.

use crate::types::{
    BridgeKeptLackedWork, BridgeLackedWork, BridgeLackedWorkContent, BridgeLackedWorkPart,
    BridgeLackedWorkWriter,
};
use bae_bridge_shared::{BridgeCreditRole, BridgeLackedFailure, BridgePersonLink, BridgeWorkPage};
use bae_records::LackedFailure;
use bae_store::{DbError, Store};
use bae_types::credit_role::CreditedAs;

// What the page's head and its state read: a row for every id, the work's words null where
// none of the lists, another work's parts, a lacked album's tracks and a kept page has it.
coven::read!(
    LackedWorkHeadOf(work: String) {
        network_usable: Option<bool>,
        failure: Option<String>,
        held_work: Option<String>,
        listed_title: Option<String>,
        part_title: Option<String>,
        album_work_title: Option<String>,
        kept_title: Option<String>,
        work_type: Option<String>,
    },
    r#"
    SELECT network.network_usable, failed.failure, held.held_work, listed.listed_title,
           part.part_title, album.album_work_title, kept.kept_title, kept.work_type
    FROM @bae_store::network::NetworkUsable AS network
    JOIN @bae_records::records::lacked_work_fragments::LackedWorkReadFailure(work_key: :work)
         AS failed ON 1
    JOIN @bae_records::records::lacked_work_fragments::LackedWorkHeld(work_key: :work)
         AS held ON 1
    LEFT JOIN @bae_records::records::lacked_work_fragments::ListedWorkTitle(work_key: :work)
           AS listed ON 1
    LEFT JOIN @bae_records::records::lacked_work_fragments::LackedPartTitle(work_key: :work)
           AS part ON 1
    LEFT JOIN @bae_records::records::lacked_work_fragments::LackedAlbumWorkTitle(work_key: :work)
           AS album ON 1
    LEFT JOIN @bae_records::records::lacked_work_fragments::KeptLackedWork(work_key: :work)
           AS kept ON 1
"#
);

// The title of the lacked work's page, from the kept page, else from what names the work.
coven::read!(
    LackedWorkTitleOf(work: String) { title: Option<String> },
    r#"
    SELECT COALESCE(kept.kept_title, listed.listed_title, part.part_title,
                    album.album_work_title) AS title
    FROM (SELECT 1) AS asked
    LEFT JOIN @bae_records::records::lacked_work_fragments::ListedWorkTitle(work_key: :work)
           AS listed ON 1
    LEFT JOIN @bae_records::records::lacked_work_fragments::LackedPartTitle(work_key: :work)
           AS part ON 1
    LEFT JOIN @bae_records::records::lacked_work_fragments::LackedAlbumWorkTitle(work_key: :work)
           AS album ON 1
    LEFT JOIN @bae_records::records::lacked_work_fragments::KeptLackedWork(work_key: :work)
           AS kept ON 1
"#
);

/// Follow the title of the lacked work the request names, from none. Following it says
/// nothing of the page being open.
pub(crate) fn subscribe_lacked_work_title(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<String>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |work| {
            Ok(coven::Maybe::new(work.clone(), |work| LackedWorkTitleOfParams {
                work: work.clone(),
            }))
        })
        .process(|_, rows| {
            Ok(rows.and_then(|(_, rows)| rows.into_iter().next()).and_then(|row| row.title))
        })
}

coven::read!(
    LackedWorkWritersOf(work: String) {
        writer_id: String,
        writer_person_name: String,
        writer_name: Option<String>,
        writer_role: String,
        writer_role_words: Option<String>,
        writer_qualifiers: String,
        writer_page: String,
        writer_picture: Option<String>,
    },
    r#"
    SELECT writer.writer_id, writer.writer_person_name, writer.writer_name,
           writer.writer_role, writer.writer_role_words, writer.writer_qualifiers,
           page.page AS writer_page, page.picture AS writer_picture
    FROM @bae_records::records::lacked_work_fragments::KeptLackedWorkPerson(work_key: :work)
         AS writer
    JOIN @bae_views::person_pages::PersonPages AS page ON page.person_id = writer.writer_id
    ORDER BY writer.writer_position
"#
);

coven::read!(
    LackedWorkPartsOf(work: String) {
        part_key: String,
        part_title: String,
        part_credit: Option<String>,
        part_held_work: Option<String>,
    },
    r#"
    SELECT part.part_key, part.part_title, part.part_credit, part.part_held_work
    FROM @bae_records::records::lacked_work_fragments::KeptLackedWorkPart(work_key: :work)
         AS part
    ORDER BY part.part_position
"#
);

/// Follow the page of the lacked work the request names, from none.
pub(crate) fn subscribe_lacked_work(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeLackedWork>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |work| {
            Ok(coven::Maybe::new(work.clone(), |work| {
                coven::Both(
                    LackedWorkHeadOfParams { work: work.clone() },
                    coven::Both(
                        LackedWorkWritersOfParams { work: work.clone() },
                        LackedWorkPartsOfParams { work: work.clone() },
                    ),
                )
            }))
        })
        .process(|_, rows| {
            let Some((work, (head, (writers, parts)))) = rows else {
                return Ok(None);
            };
            let Some(head) = head.into_iter().next() else { return Ok(None) };
            let named = head.listed_title.or(head.part_title).or(head.album_work_title);
            let Some(title) = head.kept_title.clone().or(named) else { return Ok(None) };
            let content = match head.kept_title {
                Some(_) => {
                    BridgeLackedWorkContent::Kept { work: kept(head.work_type, writers, parts)? }
                }
                None if head.failure.is_some() || head.network_usable == Some(false) => {
                    let failure = match head.failure.as_deref() {
                        Some(column) => LackedFailure::from_column(column)?,
                        // The device has no network to read it with.
                        None => LackedFailure::MayPass,
                    };
                    BridgeLackedWorkContent::Unread {
                        failure: BridgeLackedFailure::from_core(failure),
                    }
                }
                None => BridgeLackedWorkContent::Fetching,
            };
            let musicbrainz_url = format!("https://musicbrainz.org/work/{work}").parse().map_err(
                |error: url::ParseError| {
                    DbError::unreadable("a lacked work's id", format!("{work}: {error}"))
                },
            )?;
            let held_work_id = head.held_work;
            Ok(Some(BridgeLackedWork { title, musicbrainz_url, held_work_id, content }))
        })
}

/// What the page shows of what bae keeps of a work.
fn kept(
    work_type: Option<String>,
    writers: Vec<LackedWorkWritersOfRow>,
    parts: Vec<LackedWorkPartsOfRow>,
) -> Result<BridgeKeptLackedWork, DbError> {
    let writers = writers.into_iter().map(writer).collect::<Result<_, DbError>>()?;
    let parts = parts
        .into_iter()
        .map(|part| BridgeLackedWorkPart {
            page: match part.part_held_work {
                Some(work_id) => BridgeWorkPage::Held { work_id },
                None => BridgeWorkPage::Lacked { work_key: part.part_key.clone() },
            },
            title: part.part_title,
            writers: part.part_credit,
        })
        .collect();
    Ok(BridgeKeptLackedWork { work_type, writers, parts })
}

fn writer(row: LackedWorkWritersOfRow) -> Result<BridgeLackedWorkWriter, DbError> {
    let role =
        CreditedAs::from_columns(&row.writer_role, row.writer_role_words, &row.writer_qualifiers)
            .map_err(|error| DbError::unreadable("a lacked work's role", error.to_string()))?;
    let link = match row.writer_page.as_str() {
        "artist" => BridgePersonLink::Artist { id: row.writer_id.clone() },
        "composer" => BridgePersonLink::Composer { id: row.writer_id.clone() },
        page => return Err(DbError::unreadable("a person's page", page)),
    };
    let picture = bae_records::person_image_ref(&row.writer_id, row.writer_picture);
    Ok(BridgeLackedWorkWriter {
        name: row.writer_name.unwrap_or(row.writer_person_name),
        link,
        picture,
        role: BridgeCreditRole::from_core(role),
    })
}

#[cfg(test)]
#[path = "lacked_work_tests.rs"]
mod tests;
