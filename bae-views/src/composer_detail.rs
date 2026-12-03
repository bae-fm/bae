//! A composer's page: the composer and the work it opens first, and the
//! page's rows (its works, then its unlinked release credits, then its
//! unlinked track credits) read in windows from `composer_detail_row`, which
//! holds them in the page's order.
//!
//! Its tables and the triggers keeping them are `composer_detail.sql`.

use super::*;
use crate::album_detail::{ComposerDetail, ComposerDetailItem, ComposerDetailRow, ComposerHeading};
use crate::composer::work_summary;
use crate::track_lists::track_ids;
use bae_store::list_windows::SortValue;
use bae_store::statement_optional;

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

impl LibraryViews {
    /// The tracks of the composer `artist_id`'s unlinked track credits from
    /// `anchor` to `target` in the order their page lists them, each track
    /// once at its first credit.
    pub async fn composer_credit_track_range(
        &self,
        artist_id: String,
        anchor: String,
        target: String,
    ) -> Result<Vec<String>, DbError> {
        let statement = ComposerCreditTrackRangeParams { artist: artist_id, anchor, target };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }

    /// The tracks of `picked` that the composer `artist_id`'s page credits, in
    /// the order it lists them.
    pub async fn composer_credit_picked_tracks(
        &self,
        artist_id: String,
        picked: Vec<String>,
    ) -> Result<Vec<String>, DbError> {
        let picked = serde_json::json!(picked).to_string();
        let statement = ComposerCreditPickedTracksParams { artist: artist_id, picked };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }

    #[cfg(test)]
    pub(crate) async fn find_composer_detail(
        &self,
        artist_id: &str,
    ) -> Result<Option<DbComposerDetail>, DbError> {
        let artist_id = artist_id.to_string();
        self.store.read(move |sql| find_composer_detail_on(&sql, &artist_id)).await
    }

    /// Follow the composer `initial` names, or none. The detail view moves to
    /// another composer through the request handle, not another query.
    pub fn subscribe_composer_detail(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, ComposerDetailProjection, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, |artist_id| {
                Ok(coven::Maybe::new(artist_id.clone(), |artist| ComposerHeadParams {
                    artist: artist.clone(),
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<ComposerHeadParams, _>(rows))
                    .transpose()?
                    .flatten();
                Ok(ComposerDetailProjection { detail: composer_detail_rows_of(row)? })
            })
    }

    /// The rows of `artist_id`'s page from `offset`, at most `limit`.
    #[cfg(test)]
    pub(crate) async fn get_composer_detail_rows(
        &self,
        artist_id: &str,
        offset: u64,
        limit: u64,
    ) -> Result<Vec<DbComposerDetailRow>, DbError> {
        let artist_id = artist_id.to_string();
        let page = ListPage { offset, limit };
        self.store
            .read(move |sql| {
                sql.reads(&composer_page_read(&artist_id, page))?
                    .into_iter()
                    .map(row_of_entry)
                    .collect()
            })
            .await
    }

    /// Follow one window of `artist_id`'s page: the rows at or after a key of
    /// its order, which coven reruns for a write at or before the last of them.
    pub fn subscribe_composer_detail_window(
        &self,
        artist_id: &str,
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<
        ListWindow,
        WindowRead<DbComposerDetailRow>,
        bae_store::DbError,
    > {
        let artist_id = artist_id.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |window| {
                composer_page_window_read(&artist_id, PageParts::Whole, window)
            })
            .process(composer_page_window_of)
    }

    /// Follow one page of the rows of `artist_id`'s composer page: the rows
    /// at the page's places as each write leaves them.
    pub fn subscribe_composer_detail_page(
        &self,
        artist_id: &str,
        page: ListPage,
    ) -> coven::LiveQuery<crate::ListRows, bae_store::DbError> {
        let artist_id = artist_id.to_string();
        self.store.subscribe(composer_page_read(&artist_id, page)).process(|rows| {
            Ok(composer_detail_rows(rows.into_iter().map(row_of_entry).collect::<Result<_, _>>()?))
        })
    }

    /// Follow how many rows `artist_id`'s page holds. The count runs as a
    /// separate query from the windows' rows.
    pub fn subscribe_composer_detail_count(
        &self,
        artist_id: &str,
        parts: PageParts,
    ) -> coven::LiveQuery<u64, bae_store::DbError> {
        let artist_id = artist_id.to_string();
        self.store
            .subscribe_row(ComposerPageLengthParams {
                artist: artist_id,
                max_section: parts.max_section(),
            })
            .process(|row| list_count(row.entries))
    }

    /// Follow how many rows of `artist_id`'s page come before the row at a
    /// key; the caller changes the key on the same query.
    pub fn subscribe_composer_detail_position(
        &self,
        artist_id: &str,
        parts: PageParts,
        initial: OrderKey,
    ) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
        let artist_id = artist_id.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |key| {
                composer_page_rows_before_read(&artist_id, parts, key)
            })
            .process(|_, rows| {
                list_count(exactly_one::<ComposerPageRowsBeforeParams, _>(rows)?.entries)
            })
    }

    /// The key of the row at `position` of `artist_id`'s page, or of its last
    /// row when it ends before it; `None` for an empty page.
    pub async fn composer_detail_key_at(
        &self,
        artist_id: &str,
        parts: PageParts,
        position: u64,
    ) -> Result<Option<OrderKey>, DbError> {
        let artist_id = artist_id.to_string();
        self.store.read(move |sql| composer_page_key_at_on(&sql, &artist_id, parts, position)).await
    }
}

/// One delivery of a composer's page above its rows, as the detail view
/// shows it.
pub fn resolve_composer_detail_projection(
    projection: ComposerDetailProjection,
) -> Option<ComposerDetail> {
    projection.detail.map(composer_detail_of)
}

/// Converts the composer and the work its page opens first, as the database
/// read returned them, into the page's `ComposerDetail`.
fn composer_detail_of(raw: DbComposerDetail) -> ComposerDetail {
    ComposerDetail { composer: raw.composer, default_work_id: raw.default_work_id }
}

/// One delivery of a composer's page's window as the page shows it.
pub fn resolve_composer_detail_window(
    read: WindowRead<DbComposerDetailRow>,
) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, composer_detail_rows)
}

/// A composer's page's rows as the page shows them.
pub(crate) fn composer_detail_rows(rows: Vec<DbComposerDetailRow>) -> crate::ListRows {
    crate::ListRows::ComposerPage(rows.into_iter().map(composer_detail_row_of).collect())
}

/// A row of a composer's page as its read found it, with the heading it
/// opens.
fn composer_detail_row_of(raw: DbComposerDetailRow) -> ComposerDetailRow {
    let DbComposerDetailRow { entry, opens_heading, item } = raw;
    let item = match item {
        DbComposerDetailItem::Work { work, part } => ComposerDetailItem::Work { work, part },
        DbComposerDetailItem::ReleaseCredit(credit) => ComposerDetailItem::ReleaseCredit(credit),
        DbComposerDetailItem::TrackCredit(credit) => ComposerDetailItem::TrackCredit(credit),
    };
    ComposerDetailRow { id: entry, heading: opens_heading.then(|| heading_over(&item)), item }
}

/// Where a composer's page puts its headings: one over each of its parts
/// (`composer_detail_row.section`), opened by the part's first row
/// ([`ComposerPageEntry`]), worded by what the part lists.
fn heading_over(item: &ComposerDetailItem) -> ComposerHeading {
    match item {
        ComposerDetailItem::Work { .. } => ComposerHeading::Works,
        ComposerDetailItem::ReleaseCredit(_) => ComposerHeading::Credits,
        ComposerDetailItem::TrackCredit(_) => ComposerHeading::Recordings,
    }
}

// What each row of a composer's page shows, by the row's number: a work with
// its summary and cover, or a credit with its role and its release's album,
// and for a track credit its track and the composer; and whether the row is
// the first of its part of the page, which opens the part's heading.
coven::fragment!(
    ComposerPageEntry { opens_heading: bool },
    r#"
    SELECT listing.entry AS row_entry, listing.section AS part, listing.place AS indent,
           ((SELECT first.entry FROM composer_detail_row AS first
             WHERE first.artist_id = listing.artist_id AND first.section = listing.section
             ORDER BY first.section, first.group_title_sort_key, first.sort_group_album, first.sort_group_order, first.group_id, first.sort_place, first.sort_title, first.sort_position, first.item_id
             LIMIT 1) = listing.entry) AS opens_heading,
           work.*, work_cover.*, release_credit.*, track_credit.*, release.*,
           album.*, composer.*, systems.*, credited_track.*
    FROM composer_detail_row AS listing
    LEFT JOIN @bae_records::records::browse_fragments::WorkSummary AS work
           ON listing.section = 0 AND work.work_id = listing.item_id
    LEFT JOIN @bae_records::records::files::CoverVersion AS work_cover
           ON work_cover.id = work.representative_release_id
    LEFT JOIN @bae_records::records::browse_fragments::ReleaseRoleCredit AS release_credit
           ON listing.section = 1 AND release_credit.role_id = listing.item_id
    LEFT JOIN @bae_records::records::browse_fragments::TrackRoleCredit AS track_credit
           ON listing.section = 2 AND track_credit.role_id = listing.item_id
    LEFT JOIN @bae_records::records::track_display::ListedTracks(stars: @bae_people::people::fragments::OwnTrackStars) AS credited_track
           ON credited_track.listed_track_id = track_credit.track_id
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS release
           ON listing.section <> 0 AND release.release_id = listing.group_id
    LEFT JOIN @bae_records::records::browse_fragments::AlbumRecord AS album
           ON album.album_id = release.album_id
    LEFT JOIN @bae_records::records::browse_fragments::ArtistRecord AS composer
           ON listing.section = 2 AND composer.artist_id = listing.artist_id
    JOIN @bae_people::people::rating_systems::LibraryRatingSystems AS systems ON 1
"#
);

// The rows of the composer `artist`'s page at or after a key of its order, at
// most `limit`, each with its key. The order is the page's index's: its terms
// after the artist, which end with terms that tell every row of a page apart.
coven::read!(
    writer ComposerPageWindow(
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
    FROM composer_detail_row AS listing
    CROSS JOIN @crate::composer_detail::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section <= :max_section
      AND (listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id)
          >= (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4, :order_key_5, :order_key_6, :order_key_7, :order_key_8)
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit
"#
);

// The track credits of the composer `artist`'s page numbered from 1 in its
// order: the tracks of its unlinked track credits, one row for each credit.
coven::fragment!(
    ComposerCreditsOrdered(artist: String) { track_id: String, place: i64 },
    r#"
    SELECT track_credit.track_id,
           ROW_NUMBER() OVER (ORDER BY listing.group_title_sort_key, listing.sort_group_album,
                                       listing.sort_group_order, listing.group_id,
                                       listing.sort_place, listing.sort_title,
                                       listing.sort_position, listing.item_id) AS place
    FROM composer_detail_row AS listing
    JOIN @bae_records::records::browse_fragments::TrackRoleCredit AS track_credit
      ON track_credit.role_id = listing.item_id
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 2
"#
);

// The tracks of the composer `artist`'s track credits from `anchor` to `target` in the order its page lists them.
coven::read!(
    writer ComposerCreditTrackRange(artist: String, anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::composer_detail::ComposerCreditsOrdered(artist: :artist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that the composer `artist`'s page credits, in the order it lists them.
coven::read!(
    writer ComposerCreditPickedTracks(artist: String, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::composer_detail::ComposerCreditsOrdered(artist: :artist) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// [`ComposerPageWindow`] from the page's top.
coven::read!(
    writer ComposerPageTop(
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
    FROM composer_detail_row AS listing
    CROSS JOIN @crate::composer_detail::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section <= :max_section
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit
"#
);

// The rows of the composer `artist`'s page at the places from `offset`, at
// most `limit`.
coven::read!(
    writer ComposerPageRows(artist: String, max_section: i64, offset: i64, limit: i64),
    r#"
    SELECT shown.*
    FROM composer_detail_row AS listing
    CROSS JOIN @crate::composer_detail::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section <= :max_section
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit OFFSET :offset
"#
);

// How many rows the composer `artist`'s page lists, and how many of them are
// works, not the parts beneath a work.
coven::read!(
    writer ComposerPageLength(artist: String, max_section: i64) { entries: i64, works: i64 },
    r#"
    SELECT COUNT(*) AS entries,
           COALESCE(SUM(listing.section = 0 AND listing.place = 0), 0) AS works
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section <= :max_section
"#
);

// How many rows of the composer `artist`'s page come before a key of its
// order.
coven::read!(
    writer ComposerPageRowsBefore(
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
    ) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section <= :max_section
      AND (listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id)
          < (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4, :order_key_5, :order_key_6, :order_key_7, :order_key_8)
"#
);

// The key of the row at the place `index` of the composer `artist`'s page, or
// of its last row when the page ends before it. SQLite reads the offset -1 of
// an empty page as 0, where there is no row.
coven::read!(
    writer ComposerPageKeyAt(artist: String, max_section: i64, index: i64) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue, order_key_4: SortValue, order_key_5: SortValue, order_key_6: SortValue, order_key_7: SortValue, order_key_8: SortValue },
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
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section <= :max_section
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*) FROM composer_detail_row AS counted
         WHERE counted.artist_id = (SELECT asked2.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked2
              WHERE asked2.artist_id = :artist)
           AND counted.section <= :max_section) - 1)
"#
);

// The composer `artist` as the composer list shows it, with the first work its
// page lists; no row for an artist the list doesn't show.
coven::read!(
    writer ComposerHead(artist: String) { default_work_id: Option<String> },
    r#"
    SELECT shown.*,
           (SELECT listing.item_id
            FROM composer_detail_row AS listing
            WHERE listing.artist_id = :artist AND listing.section = 0
            ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
            LIMIT 1) AS default_work_id
    FROM @crate::composer::ListedComposer AS shown
    WHERE shown.listed_id = :artist
"#
);

/// The nine values of the page's order `key` holds. Only the page's reads make
/// its keys.
fn page_key_values(key: &OrderKey) -> Result<[SortValue; 9], DbError> {
    key.values_array().ok_or_else(|| DbError::unreadable("a composer page key", key.values().len()))
}

/// The read of the `window` of `artist_id`'s page, each row with its key: from
/// the page's first row for a window from its top, else from the window's key.
pub(crate) fn composer_page_window_read(
    artist_id: &str,
    parts: PageParts,
    window: &ListWindow,
) -> Result<coven::ReadAs<(ComposerPageEntry, OrderKey)>, DbError> {
    let artist = artist_id.to_string();
    let max_section = parts.max_section();
    let limit = bae_store::list_windows::sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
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
                (row.shown, key)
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

/// The `window` of a composer's page as its read returned it, each row with
/// its key.
pub(crate) fn composer_page_window_of(
    window: &ListWindow,
    rows: Vec<(ComposerPageEntry, OrderKey)>,
) -> Result<WindowRead<DbComposerDetailRow>, DbError> {
    let rows = rows
        .into_iter()
        .map(|(shown, key)| Ok((row_of_entry(shown)?, key)))
        .collect::<Result<_, DbError>>()?;
    Ok(WindowRead { window: window.clone(), rows })
}

/// The read of the rows of `artist_id`'s page at `page`'s places.
fn composer_page_read(artist_id: &str, page: ListPage) -> coven::ReadAs<ComposerPageEntry> {
    let statement = ComposerPageRowsParams {
        artist: artist_id.to_string(),
        max_section: PageParts::Whole.max_section(),
        offset: bae_store::list_windows::sql_bound(page.offset),
        limit: bae_store::list_windows::sql_bound(page.limit),
    };
    coven::ReadAs::new(statement, |row| row.shown)
}

/// The read of how many rows of `artist_id`'s page come before the row at
/// `key`.
fn composer_page_rows_before_read(
    artist_id: &str,
    parts: PageParts,
    key: &OrderKey,
) -> Result<ComposerPageRowsBeforeParams, DbError> {
    let [order_key_0, order_key_1, order_key_2, order_key_3, order_key_4, order_key_5, order_key_6, order_key_7, order_key_8] =
        page_key_values(key)?;
    let statement = ComposerPageRowsBeforeParams {
        artist: artist_id.to_string(),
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
    Ok(statement)
}

/// The key of the row at `position` of `artist_id`'s page, or of its last row.
fn composer_page_key_at_on(
    sql: &ReadContext<'_>,
    artist_id: &str,
    parts: PageParts,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let statement = ComposerPageKeyAtParams {
        artist: artist_id.to_string(),
        max_section: parts.max_section(),
        index: bae_store::list_windows::sql_bound(position),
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

/// A row of a composer's page, read by its part of the page: the works (0),
/// the release credits (1) or the track credits (2).
pub(crate) fn row_of_entry(entry: ComposerPageEntry) -> Result<DbComposerDetailRow, DbError> {
    let ComposerPageEntry {
        row_entry,
        part,
        indent,
        opens_heading,
        work,
        work_cover,
        release_credit,
        track_credit,
        credited_track,
        release: _,
        album,
        composer,
        systems,
    } = entry;
    let missing = |what: &str| {
        DbError::unreadable(format!("the {what} of composer page row {row_entry}"), part)
    };
    let item = match part {
        0 => DbComposerDetailItem::Work {
            work: work_summary(work.ok_or_else(|| missing("work"))?, work_cover)?,
            part: indent == Some(1),
        },
        1 => DbComposerDetailItem::ReleaseCredit(DbReleaseRoleSummary {
            role: release_credit.ok_or_else(|| missing("credit"))?.into_role()?,
            album: album.ok_or_else(|| missing("album"))?.into_album()?,
        }),
        2 => DbComposerDetailItem::TrackCredit(DbTrackRoleSummary {
            role: track_credit.ok_or_else(|| missing("credit"))?.into_role()?,
            track: bae_people::people::ListedTrack::of_left_joined(
                credited_track,
                systems.track_system()?,
            )?,
            artist: composer.ok_or_else(|| missing("composer"))?.into_artist()?,
        }),
        other => return Err(DbError::unreadable("a composer page row's section", other)),
    };
    Ok(DbComposerDetailRow { entry: row_entry, opens_heading, item })
}

/// The composer `artist_id` names, with the first work its page lists;
/// `None` when the composer list doesn't show it.
#[cfg(test)]
fn find_composer_detail_on(
    sql: &ReadContext<'_>,
    artist_id: &str,
) -> Result<Option<DbComposerDetail>, DbError> {
    let statement = ComposerHeadParams { artist: artist_id.to_string() };
    composer_detail_rows_of(statement_optional(sql, &statement)?)
}

/// The composer as its head row holds it.
fn composer_detail_rows_of(
    row: Option<ComposerHeadRow>,
) -> Result<Option<DbComposerDetail>, DbError> {
    row.map(|row| {
        Ok(DbComposerDetail {
            composer: row.shown.into_summary()?,
            default_work_id: row.default_work_id,
        })
    })
    .transpose()
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComposerDetailProjection {
    pub detail: Option<DbComposerDetail>,
}

#[cfg(test)]
#[path = "composer_detail_tests.rs"]
mod tests;
