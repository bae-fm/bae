//! A composer's page: its rows, which are its works, then its unlinked release
//! credits, then its unlinked track credits, read in windows, pages, counts and
//! positions from the page's order. A person page's *Works* section reads the
//! works alone. Each read answers for the artist the asked one shows as after
//! merges.

use crate::types::{
    BridgeComposerDetailItem, BridgeComposerDetailRow, BridgeComposerHeading, BridgePersonWork,
    BridgeReleaseRoleSummary, BridgeTrackRoleSummary,
};
use bae_bridge_shared::reads::work_rows::{ListedTrackRow, ListedWork};
use bae_records::records::browse_fragments::{
    AlbumRecord, PersonRecord, ReleaseRoleCredit, TrackRoleCredit,
};
use bae_store::list_windows::{sql_bound, window_with_start, OrderKey, SortValue, WindowWithStart};
use bae_store::query::to_u64;
use bae_store::{
    exactly_one, statement_optional, DbError, ListPage, ListWindow, ReadContext, Store, WindowRead,
};

/// Which rows of a composer's page a read lists: the whole page, or its
/// works alone, which a person's *Works* section shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageParts {
    Whole,
    WorksOnly,
}

impl PageParts {
    /// The last part of the page (`composer_detail_row.section`) the reads list.
    pub(crate) fn max_section(self) -> i64 {
        match self {
            Self::Whole => 2,
            Self::WorksOnly => 0,
        }
    }
}

/// How long a composer's page, or its works alone, is: its rows, which include
/// the parts beneath each work, and how many of them are works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PageLength {
    pub rows: u64,
    pub works: u64,
}

// What each row of a composer's page shows, by the row's number: a work, or a
// credit with its release's album, and for a track credit its track and the
// composer; and whether the row is the first of its part of the page, which
// opens the part's heading.
coven::fragment!(
    ComposerPageEntry { opens_heading: bool, row_group: String },
    r#"
    SELECT listing.entry AS row_entry, listing.section AS part, listing.place AS indent,
           listing.group_id AS row_group,
           ((SELECT first.entry
             FROM @bae_views::composer_detail::ComposerPageListing AS first
             WHERE first.person_id = listing.person_id AND first.section = listing.section
             ORDER BY first.section, first.group_title_sort_key, first.sort_group_album, first.sort_group_order, first.group_id, first.sort_place, first.sort_title, first.sort_position, first.item_id
             LIMIT 1) = listing.entry) AS opens_heading,
           work.*, release_credit.*, track_credit.*, album.*, composer.*, credited_track.*
    FROM @bae_views::composer_detail::ComposerPageListing AS listing
    LEFT JOIN @bae_bridge_shared::reads::work_rows::ListedWork AS work
           ON listing.section = 0 AND work.work_id = listing.item_id
    LEFT JOIN @bae_records::records::browse_fragments::ReleaseRoleCredit AS release_credit
           ON listing.section = 1 AND release_credit.role_id = listing.item_id
    LEFT JOIN @bae_records::records::browse_fragments::TrackRoleCredit AS track_credit
           ON listing.section = 2 AND track_credit.role_id = listing.item_id
    LEFT JOIN @bae_bridge_shared::reads::work_rows::ListedTrackRow AS credited_track
           ON credited_track.listed_track_id = track_credit.track_id
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS release
           ON listing.section <> 0 AND release.release_id = listing.group_id
    LEFT JOIN @bae_records::records::browse_fragments::AlbumRecord AS album
           ON album.album_id = release.album_id
    LEFT JOIN @bae_records::records::browse_fragments::PersonRecord AS composer
           ON listing.section = 2 AND composer.person_id = listing.person_id
"#
);

// The rows of the composer `artist`'s page at or after a key of its order, at
// most `limit`, each with its key. The order is the page's index's: its terms
// after the artist, which end with terms that tell every row of a page apart.
coven::read!(
    ComposerPageWindow(
        artist: String,
        max_section: i64,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue,
        order_key_4: SortValue,
        order_key_5: SortValue,
        order_key_6: SortValue,
        order_key_7: SortValue,
        order_key_8: SortValue,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue, order_key_4: SortValue, order_key_5: SortValue, order_key_6: SortValue, order_key_7: SortValue, order_key_8: SortValue },
    r#"
    SELECT listing.section AS order_key_0,
           listing.group_title_sort_key AS order_key_1,
           listing.sort_group_album AS order_key_2,
           listing.sort_group_order AS order_key_3,
           listing.group_id AS order_key_4,
           listing.sort_place AS order_key_5,
           listing.sort_title AS order_key_6,
           listing.sort_position AS order_key_7,
           listing.item_id AS order_key_8,
           shown.*
    FROM @bae_views::composer_detail::ComposerPageListing AS listing
    CROSS JOIN @crate::reads::composer_page::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
      AND listing.section <= :max_section
      AND (listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id)
          >= (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4, :order_key_5, :order_key_6, :order_key_7, :order_key_8)
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit
"#
);

// [`ComposerPageWindow`] from the page's top.
coven::read!(
    ComposerPageTop(
        artist: String,
        max_section: i64,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue, order_key_4: SortValue, order_key_5: SortValue, order_key_6: SortValue, order_key_7: SortValue, order_key_8: SortValue },
    r#"
    SELECT listing.section AS order_key_0,
           listing.group_title_sort_key AS order_key_1,
           listing.sort_group_album AS order_key_2,
           listing.sort_group_order AS order_key_3,
           listing.group_id AS order_key_4,
           listing.sort_place AS order_key_5,
           listing.sort_title AS order_key_6,
           listing.sort_position AS order_key_7,
           listing.item_id AS order_key_8,
           shown.*
    FROM @bae_views::composer_detail::ComposerPageListing AS listing
    CROSS JOIN @crate::reads::composer_page::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
      AND listing.section <= :max_section
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit
"#
);

// The rows of the composer `artist`'s page at the places from `offset`, at
// most `limit`.
coven::read!(
    ComposerPageRows(artist: String, offset: i64, limit: i64),
    r#"
    SELECT shown.*
    FROM @bae_views::composer_detail::ComposerPageListing AS listing
    CROSS JOIN @crate::reads::composer_page::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit OFFSET :offset
"#
);

// How many rows of the composer `artist`'s page its parts up to `max_section`
// are, and how many of them are works: one row.
coven::fragment!(
    ComposerListingLength complete(artist: String, max_section: i64) { entries: sql, works: sql },
    r#"
    SELECT COUNT(*) AS entries,
           COALESCE(SUM(listing.section = 0 AND listing.place = 0), 0) AS works
    FROM @bae_views::composer_detail::ComposerPageListing AS listing
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
      AND listing.section <= :max_section
"#
);

// How many rows the composer `artist`'s page lists, and how many of them are
// works, not the parts beneath a work.
coven::read!(
    ComposerPageLength(artist: String, max_section: i64) { entries: i64, works: i64 },
    r#"
    SELECT length.entries, length.works
    FROM @crate::reads::composer_page::ComposerListingLength(artist: :artist, max_section: :max_section) AS length
"#
);

// How many rows of the composer `artist`'s page come before a key of its
// order.
coven::read!(
    ComposerPageRowsBefore(
        artist: String,
        max_section: i64,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue,
        order_key_4: SortValue,
        order_key_5: SortValue,
        order_key_6: SortValue,
        order_key_7: SortValue,
        order_key_8: SortValue
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::composer_detail::ComposerPageListing AS listing
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
      AND listing.section <= :max_section
      AND (listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id)
          < (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4, :order_key_5, :order_key_6, :order_key_7, :order_key_8)
"#
);

// The key of the row at the place `index` of the composer `artist`'s page, or
// of its last row when the page ends before it. SQLite reads the offset -1 of
// an empty page as 0, where there is no row.
coven::read!(
    ComposerPageKeyAt(artist: String, max_section: i64, index: i64) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue, order_key_4: SortValue, order_key_5: SortValue, order_key_6: SortValue, order_key_7: SortValue, order_key_8: SortValue },
    r#"
    SELECT listing.section AS order_key_0,
           listing.group_title_sort_key AS order_key_1,
           listing.sort_group_album AS order_key_2,
           listing.sort_group_order AS order_key_3,
           listing.group_id AS order_key_4,
           listing.sort_place AS order_key_5,
           listing.sort_title AS order_key_6,
           listing.sort_position AS order_key_7,
           listing.item_id AS order_key_8
    FROM @bae_views::composer_detail::ComposerPageListing AS listing
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
      AND listing.section <= :max_section
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*) FROM @bae_views::composer_detail::ComposerPageListing AS counted
         WHERE counted.person_id = (SELECT asked2.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked2
              WHERE asked2.person_id = :artist)
           AND counted.section <= :max_section) - 1)
"#
);

/// The nine values of the page's order `key` holds. Only the page's reads make
/// its keys.
fn page_key_values(key: &OrderKey) -> Result<[SortValue; 9], DbError> {
    key.values_array().ok_or_else(|| DbError::unreadable("a composer page key", key.values().len()))
}

/// The read of the `window` of `person_id`'s page: its rows, and how many of
/// the page's rows come before its key.
fn window_read<Entry: 'static>(
    person_id: &str,
    parts: PageParts,
    window: &ListWindow,
    entry: fn(ComposerPageEntry) -> Entry,
) -> Result<WindowWithStart<coven::ReadAs<(Entry, OrderKey)>>, DbError> {
    let rows = window_rows_read(person_id, parts, window, entry)?;
    window_with_start(window, rows, |key| rows_before_read(person_id, parts, key))
}

/// The read of the rows in `window` of `person_id`'s page, each with its key:
/// from the page's first row for a window from its top, else from the
/// window's key.
pub(crate) fn window_rows_read<Entry: 'static>(
    person_id: &str,
    parts: PageParts,
    window: &ListWindow,
    entry: fn(ComposerPageEntry) -> Entry,
) -> Result<coven::ReadAs<(Entry, OrderKey)>, DbError> {
    let artist = person_id.to_string();
    let max_section = parts.max_section();
    let limit = sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, move |row| {
                let key = OrderKey::new(vec![
                    row.order_key_0,
                    row.order_key_1,
                    row.order_key_2,
                    row.order_key_3,
                    row.order_key_4,
                    row.order_key_5,
                    row.order_key_6,
                    row.order_key_7,
                    row.order_key_8,
                ]);
                (entry(row.shown), key)
            })
        };
    }
    Ok(match &window.from {
        None => rows!(ComposerPageTopParams { artist, max_section, limit }),
        Some(from) => {
            let [order_key_0, order_key_1, order_key_2, order_key_3, order_key_4, order_key_5, order_key_6, order_key_7, order_key_8] =
                page_key_values(from)?;
            rows!(ComposerPageWindowParams {
                artist,
                max_section,
                order_key_0,
                order_key_1,
                order_key_2,
                order_key_3,
                order_key_4,
                order_key_5,
                order_key_6,
                order_key_7,
                order_key_8,
                limit,
            })
        }
    })
}

/// The read of how many rows of `person_id`'s page come before the row at
/// `key`.
pub(crate) fn rows_before_read(
    person_id: &str,
    parts: PageParts,
    key: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    let [order_key_0, order_key_1, order_key_2, order_key_3, order_key_4, order_key_5, order_key_6, order_key_7, order_key_8] =
        page_key_values(key)?;
    let statement = ComposerPageRowsBeforeParams {
        artist: person_id.to_string(),
        max_section: parts.max_section(),
        order_key_0,
        order_key_1,
        order_key_2,
        order_key_3,
        order_key_4,
        order_key_5,
        order_key_6,
        order_key_7,
        order_key_8,
    };
    Ok(coven::ReadAs::new(statement, |row| row.entries))
}

/// The key of the row at `position` of `person_id`'s page, or of its last row.
pub(crate) fn key_at_on(
    sql: &ReadContext<'_>,
    person_id: &str,
    parts: PageParts,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let statement = ComposerPageKeyAtParams {
        artist: person_id.to_string(),
        max_section: parts.max_section(),
        index: sql_bound(position),
    };
    Ok(statement_optional(sql, &statement)?.map(|row| {
        OrderKey::new(vec![
            row.order_key_0,
            row.order_key_1,
            row.order_key_2,
            row.order_key_3,
            row.order_key_4,
            row.order_key_5,
            row.order_key_6,
            row.order_key_7,
            row.order_key_8,
        ])
    }))
}

/// A release's credit as its row shows it.
fn release_credit_row(
    credit: ReleaseRoleCredit,
    album: AlbumRecord,
) -> Result<BridgeReleaseRoleSummary, DbError> {
    let credit = credit.into_role()?;
    let album = album.into_album()?;
    Ok(BridgeReleaseRoleSummary {
        release_id: credit.release_id,
        album_id: album.id,
        album_title: album.title,
        role: bae_bridge_shared::BridgeCreditRole::from_core(credit.role),
    })
}

/// A track's credit as its row shows it.
fn track_credit_row(
    credit: TrackRoleCredit,
    track: ListedTrackRow,
    composer: PersonRecord,
) -> Result<BridgeTrackRoleSummary, DbError> {
    let credit = credit.into_role()?;
    Ok(BridgeTrackRoleSummary {
        track: track.record()?,
        person_id: credit.person_id,
        person_name: composer.into_person()?.name,
        role: bae_bridge_shared::BridgeCreditRole::from_core(credit.role),
    })
}

/// The row of a composer's page that an entry shows, read by its part of the
/// page: the works (0), the release credits (1) or the track credits (2), with
/// the heading it opens.
fn page_row(entry: ComposerPageEntry) -> Result<BridgeComposerDetailRow, DbError> {
    let ComposerPageEntry {
        row_entry,
        part,
        indent,
        row_group: _,
        opens_heading,
        work,
        release_credit,
        track_credit,
        album,
        composer,
        credited_track,
    } = entry;
    let missing = |what: &str| missing_item(what, row_entry, part);
    let (item, heading) = match part {
        0 => (
            BridgeComposerDetailItem::Work {
                work: work.ok_or_else(|| missing("work"))?.record()?,
                part: indent == Some(1),
            },
            BridgeComposerHeading::Works,
        ),
        1 => (
            BridgeComposerDetailItem::ReleaseCredit {
                credit: release_credit_row(
                    release_credit.ok_or_else(|| missing("credit"))?,
                    album.ok_or_else(|| missing("album"))?,
                )?,
            },
            BridgeComposerHeading::Credits,
        ),
        2 => (
            BridgeComposerDetailItem::TrackCredit {
                credit: track_credit_row(
                    track_credit.ok_or_else(|| missing("credit"))?,
                    credited_track.ok_or_else(|| missing("track"))?,
                    composer.ok_or_else(|| missing("composer"))?,
                )?,
            },
            BridgeComposerHeading::Recordings,
        ),
        other => return Err(DbError::unreadable("a composer page row's section", other)),
    };
    Ok(BridgeComposerDetailRow { id: row_entry, heading: opens_heading.then_some(heading), item })
}

/// One entry the Works window reads from the page's works section.
pub(crate) struct ComposerWorkEntry {
    id: i64,
    parent: Option<String>,
    work: Option<ListedWork>,
}

impl ComposerWorkEntry {
    pub(crate) fn from_page(entry: ComposerPageEntry) -> Self {
        Self {
            id: entry.row_entry,
            parent: (entry.indent == Some(1)).then_some(entry.row_group),
            work: entry.work,
        }
    }

    pub(crate) fn row(self) -> Result<BridgePersonWork, DbError> {
        let work = self.work.ok_or_else(|| missing_item("work", self.id, 0))?.record()?;
        let part = self.parent.is_some();
        let page_work_id = self.parent.unwrap_or_else(|| work.work_id.clone());
        Ok(BridgePersonWork { id: self.id, work, part, page_work_id })
    }
}

fn missing_item(what: &str, row_entry: i64, part: i64) -> DbError {
    DbError::unreadable(format!("the {what} of composer page row {row_entry}"), part)
}

/// Follow one window of `person_id`'s page: the rows at or after a key of its
/// order, which coven reruns for a write at or before the last of them.
pub fn subscribe_composer_page_window(
    store: &Store,
    person_id: &str,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeComposerDetailRow>, DbError> {
    let person_id = person_id.to_string();
    store
        .subscribe_reconfigurable(initial, move |window| {
            window_read(&person_id, PageParts::Whole, window, std::convert::identity)
        })
        .process(|window, read| WindowRead::of(window, read, Ok)?.try_map_rows(page_row))
}

/// One window of the *Works* section of a person's page.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PersonWorksWindow {
    pub read: WindowRead<BridgePersonWork>,
    /// How many rows from the list's top the person's page shows.
    pub shown: u64,
}

/// Follow one window of the *Works* section of `person_id`'s page: the rows at
/// or after a key of its order, each a work or a part listed beneath one, and,
/// on the same snapshot, how many rows from the list's top the page shows.
pub(crate) fn subscribe_person_works_window(
    store: &Store,
    person_id: &str,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, PersonWorksWindow, DbError> {
    let person_id = person_id.to_string();
    store
        .subscribe_reconfigurable(initial, move |window| {
            let entry = ComposerWorkEntry::from_page;
            let rows = window_read(&person_id, PageParts::WorksOnly, window, entry)?;
            Ok(coven::Both(rows, crate::reads::person_page::shown_works_rows_read(&person_id)))
        })
        .process(|window, (read, shown)| {
            let shown =
                exactly_one::<crate::reads::person_page::ShownWorksRowsOfParams, _>(shown)?.entries;
            Ok(PersonWorksWindow {
                read: WindowRead::of(window, read, Ok)?.try_map_rows(ComposerWorkEntry::row)?,
                shown: to_u64(shown, "a count")?,
            })
        })
}

/// Follow one page of the rows of `person_id`'s composer page: the rows at the
/// page's places as each write leaves them.
pub(crate) fn subscribe_composer_page(
    store: &Store,
    person_id: &str,
    page: ListPage,
) -> coven::LiveQuery<Vec<BridgeComposerDetailRow>, DbError> {
    let statement = ComposerPageRowsParams {
        artist: person_id.to_string(),
        offset: sql_bound(page.offset),
        limit: sql_bound(page.limit),
    };
    store
        .subscribe(coven::ReadAs::new(statement, |row| row.shown))
        .process(|rows| rows.into_iter().map(page_row).collect())
}

/// The read of how many rows the works of `person_id`'s page are, and how many
/// works they show, as a list of parts reads them.
pub(crate) fn works_total_read(person_id: &str) -> coven::ReadAs<(i64, i64)> {
    coven::ReadAs::new(works_length(person_id), |row| (row.entries, row.works))
}

/// How many rows the works of `person_id`'s page are, on a read's snapshot.
pub(crate) fn works_rows_on(sql: &ReadContext<'_>, person_id: &str) -> Result<i64, DbError> {
    Ok(bae_store::statement_row(sql, &works_length(person_id))?.entries)
}

fn works_length(person_id: &str) -> ComposerPageLengthParams {
    ComposerPageLengthParams {
        artist: person_id.to_string(),
        max_section: PageParts::WorksOnly.max_section(),
    }
}

/// Follow how long `person_id`'s page, or its works alone, is. The count runs
/// as a separate query from the windows' rows.
pub(crate) fn subscribe_composer_page_length(
    store: &Store,
    person_id: &str,
    parts: PageParts,
) -> coven::LiveQuery<PageLength, DbError> {
    store
        .subscribe_row(ComposerPageLengthParams {
            artist: person_id.to_string(),
            max_section: parts.max_section(),
        })
        .process(|row| {
            Ok(PageLength {
                rows: to_u64(row.entries, "a count")?,
                works: to_u64(row.works, "a count")?,
            })
        })
}

/// The key of the row at `position` of `person_id`'s page, or of its last row
/// when it ends before it; `None` for an empty page.
pub(crate) async fn composer_page_key_at(
    store: &Store,
    person_id: &str,
    parts: PageParts,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let person_id = person_id.to_string();
    store.read(move |sql| key_at_on(&sql, &person_id, parts, position)).await
}

#[cfg(test)]
#[path = "composer_page_tests.rs"]
mod tests;
