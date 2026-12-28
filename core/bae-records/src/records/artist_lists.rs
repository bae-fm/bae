//! The lists of catalog artists that bae saves for people's pages (§2.3, "A
//! person's page"), and the queue of the ones this device is reading.
//!
//! Opening a person's page queues each list of the records they link that is
//! not saved, or was saved [`FRESH_FOR`] ago. A list is read a call at a time,
//! each call's answer stored in one write with where the next call starts, so
//! a read goes on after a restart from where it stopped. The write of the last
//! answer marks the list saved, takes it off the queue and, when the list was
//! saved before, takes away what this read no longer answered.
//!
//! `artist_list_batch` counts the lists of a person's batch, which the ring on
//! their page fills with. A list that joins the queue starts its row
//! (records.sql), each write of an answer counts it, and the write that leaves
//! a batch with no queued list but those held for a key deletes its rows.

use super::*;
#[cfg(any(test, feature = "test-utils"))]
use bae_catalogs::artist_lists::ListEntries;
use bae_catalogs::artist_lists::{
    AlbumPage, AlbumSection, ArtistList, ListNext, ListRead, ListedItem, RoleTargetKind,
    UnresolvedRole,
};
use bae_catalogs::musicbrainz::DiscogsPage;
use bae_store::WriteStatements as _;
use bae_types::credit_role::{CreditRole, CreditedAs};
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::BTreeMap;
use std::time::Duration;

/// How long a saved list is taken as the catalog's: a page opened later reads
/// it again, since catalogs gain releases, while a read costs calls a second
/// apart that a list which rarely changes does not repay at each opening.
pub(crate) const FRESH_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);

// Queue each list of the records the person `person_id` links that is not
// saved since `stale_before`. With `ask_now`, the ones queued already are read
// on at once, those that failed included.
coven::write!(
    QueueArtistLists(person_id: &'p str, queued_at: &'p str, stale_before: &'p str, ask_now: bool),
    r#"
    INSERT INTO artist_list_queue (list_key, artist_key, queued_at, next_at)
    SELECT wanted.list_key, wanted.artist_key, :queued_at, 0
    FROM @crate::records::artist_list_fragments::PersonArtistLists(keys: (
             SELECT shown.shown_person_id AS person_id FROM person_shown_as AS shown
             WHERE shown.person_id = :person_id)) AS wanted
    WHERE NOT EXISTS (
        SELECT 1 FROM artist_lists_saved AS kept
        WHERE kept.list_key = wanted.list_key AND kept.artist_key = wanted.artist_key
          AND julianday(kept.saved_at) > julianday(:stale_before))
    ON CONFLICT (list_key, artist_key) DO UPDATE SET next_at = 0
    WHERE :ask_now AND artist_list_queue.next_at IS NOT 0
"#
);

// The counts of each batch that has ended: the rows of the lists that no person
// who links them has a queued list beside, and that are not queued themselves,
// in each case other than a list held for a key.
coven::write!(
    DropEndedBatches,
    r#"
    DELETE FROM artist_list_batch
    WHERE NOT EXISTS (
        SELECT 1
        FROM artist_list_queue AS own
        WHERE own.list_key = artist_list_batch.list_key
          AND own.artist_key = artist_list_batch.artist_key
          AND own.failure IS NOT 'needs_key')
      AND NOT EXISTS (
        SELECT 1
        FROM people AS person
        CROSS JOIN artist_list_kinds AS kind
        CROSS JOIN artist_list_queue AS queued
                ON queued.list_key = kind.list_key
                   AND queued.artist_key = CASE kind.catalog
                           WHEN 'musicbrainz' THEN person.musicbrainz_artist_id
                           ELSE person.discogs_artist_id END
        WHERE ((artist_list_batch.list_key <> 'discogs'
                AND person.musicbrainz_artist_id = artist_list_batch.artist_key)
            OR (artist_list_batch.list_key = 'discogs'
                AND person.discogs_artist_id = artist_list_batch.artist_key))
          AND queued.failure IS NOT 'needs_key')
"#
);

// What a list has, and how much of it is fetched, after a call that answered;
// with no total, a list that starts over.
coven::write!(
    CountList(list_key: &'p str, artist_key: &'p str, total: Option<u32>, fetched: u32),
    r#"
    INSERT INTO artist_list_batch (list_key, artist_key, total, fetched)
    VALUES (:list_key, :artist_key, :total, :fetched)
    ON CONFLICT (list_key, artist_key) DO UPDATE SET
        total = excluded.total, fetched = excluded.fetched
"#
);

// What a list of roles has fetched once a call resolved some of its targets:
// its total less those left.
coven::write!(
    CountResolvedRoles(list_key: &'p str, artist_key: &'p str),
    r#"
    UPDATE artist_list_batch
    SET fetched = total - (
            SELECT COUNT(*) FROM (
                SELECT DISTINCT waiting.target, waiting.target_key
                FROM artist_list_unresolved AS waiting
                WHERE waiting.list_key = :list_key AND waiting.artist_key = :artist_key))
    WHERE list_key = :list_key AND artist_key = :artist_key
"#
);

// The first list to read now of the first person of the JSON array `pages` who
// has one: one `pages` names sooner before one it names later. A person's lists
// that no call has answered come first, so each gets its total before any is
// read on, and then each in the order bae reads them.
coven::read!(
    NextListOnPages(pages: String, now: i64) {
        list_key: String,
        artist_key: String,
        from_position: u32,
        listed: bool,
    },
    r#"
    SELECT queued.list_key, queued.artist_key, queued.from_position, queued.listed
    FROM json_each(:pages) AS page
    CROSS JOIN person_shown_as AS shown ON shown.person_id = page.value
    CROSS JOIN @crate::records::artist_list_fragments::PersonArtistLists(keys: (
             SELECT same.shown_person_id AS person_id
             FROM json_each(:pages) AS given
             CROSS JOIN person_shown_as AS same ON same.person_id = given.value)) AS wanted
            ON wanted.lists_holder = shown.shown_person_id
    CROSS JOIN artist_list_queue AS queued
            ON queued.list_key = wanted.list_key AND queued.artist_key = wanted.artist_key
    WHERE queued.next_at IS NOT NULL AND queued.next_at <= :now
    ORDER BY page.key, queued.listed OR queued.from_position > 0, wanted.list_order
    LIMIT 1
"#
);

// The list queued first of those to read now, one that no call has answered
// before any that is to be read on.
coven::read!(
    NextListQueued(now: i64) {
        list_key: String,
        artist_key: String,
        from_position: u32,
        listed: bool,
    },
    r#"
    SELECT queued.list_key, queued.artist_key, queued.from_position, queued.listed
    FROM artist_list_queue AS queued
    WHERE queued.next_at IS NOT NULL AND queued.next_at <= :now
    ORDER BY queued.listed OR queued.from_position > 0, queued.queued_at, queued.list_key,
             queued.artist_key
    LIMIT 1
"#
);

// The lists on the queue, which answers again as one is queued or is due.
coven::read!(
    QueuedLists { list_key: String, artist_key: String, next_at: Option<i64> },
    r#"
    SELECT queued.list_key, queued.artist_key, queued.next_at
    FROM artist_list_queue AS queued
    ORDER BY queued.list_key, queued.artist_key
"#
);

// The soonest time after `now` that a list is to be read on.
coven::read!(
    SoonestListRetry(now: i64) { next_at: Option<i64> },
    r#"
    SELECT queued.next_at
    FROM artist_list_queue AS queued
    WHERE queued.next_at > :now
    ORDER BY queued.next_at
    LIMIT 1
"#
);

// The roles of a list still to resolve on targets of one kind, at most
// `targets` of them.
coven::read!(
    UnresolvedRoles(list_key: String, artist_key: String, targets: i64) {
        target: String,
        target_key: String,
        role: String,
        role_words: String,
    },
    r#"
    WITH chosen AS (
        SELECT DISTINCT waiting.target, waiting.target_key
        FROM artist_list_unresolved AS waiting
        WHERE waiting.list_key = :list_key AND waiting.artist_key = :artist_key
          AND waiting.target = (
              SELECT first.target FROM artist_list_unresolved AS first
              WHERE first.list_key = :list_key AND first.artist_key = :artist_key
              ORDER BY first.target LIMIT 1)
        ORDER BY waiting.target_key
        LIMIT :targets
    )
    SELECT role.target, role.target_key, role.role, role.role_words
    FROM chosen
    CROSS JOIN artist_list_unresolved AS role
            ON role.list_key = :list_key AND role.artist_key = :artist_key
               AND role.target = chosen.target AND role.target_key = chosen.target_key
"#
);

// What the last opening of the library left: each list is read on now, those
// that failed included.
coven::write!(
    ReadEveryListNow,
    r#"
    UPDATE artist_list_queue SET next_at = 0 WHERE next_at IS NOT 0
"#
);

// The items of the JSON array `items`, each as its members name the columns.
// A read may answer one item in several calls, and an album in several of a
// call's releases: the earliest year of them stays.
coven::write!(
    StoreListedItems(list_key: &'p str, artist_key: &'p str, items: &'p str),
    r#"
    INSERT INTO artist_list_items (list_key, artist_key, item_key, title, year, credit,
                                   cover_url, release_group, discogs_master, discogs_release,
                                   part_of)
    SELECT :list_key, :artist_key, item.value ->> 'key', item.value ->> 'title',
           item.value ->> 'year', item.value ->> 'credit', item.value ->> 'cover_url',
           item.value ->> 'release_group', item.value ->> 'discogs_master',
           item.value ->> 'discogs_release', item.value ->> 'part_of'
    FROM json_each(:items) AS item
    WHERE true
    ON CONFLICT (list_key, artist_key, item_key) DO UPDATE SET
        title = excluded.title,
        year = CASE WHEN EXISTS (
                   SELECT 1 FROM artist_list_seen AS answered
                   WHERE answered.list_key = excluded.list_key
                     AND answered.artist_key = excluded.artist_key
                     AND answered.item_key = excluded.item_key)
               THEN COALESCE(MIN(artist_list_items.year, excluded.year),
                             artist_list_items.year, excluded.year)
               ELSE excluded.year END,
        credit = excluded.credit,
        cover_url = excluded.cover_url,
        release_group = excluded.release_group,
        discogs_master = excluded.discogs_master,
        discogs_release = excluded.discogs_release,
        part_of = excluded.part_of
    WHERE artist_list_items.title IS NOT excluded.title
       OR artist_list_items.year IS NOT excluded.year
       OR artist_list_items.credit IS NOT excluded.credit
       OR artist_list_items.cover_url IS NOT excluded.cover_url
       OR artist_list_items.release_group IS NOT excluded.release_group
       OR artist_list_items.discogs_master IS NOT excluded.discogs_master
       OR artist_list_items.discogs_release IS NOT excluded.discogs_release
       OR artist_list_items.part_of IS NOT excluded.part_of
"#
);

// The sections of the JSON array `sections`.
coven::write!(
    StoreListedSections(list_key: &'p str, artist_key: &'p str, sections: &'p str),
    r#"
    INSERT INTO artist_list_sections (list_key, artist_key, item_key, section, role, role_words)
    SELECT :list_key, :artist_key, listed.value ->> 'key', listed.value ->> 'section',
           listed.value ->> 'role', listed.value ->> 'role_words'
    FROM json_each(:sections) AS listed
    WHERE true
    ON CONFLICT (list_key, artist_key, item_key, section, role, role_words) DO NOTHING
"#
);

coven::write!(
    MarkListedSeen(list_key: &'p str, artist_key: &'p str, sections: &'p str),
    r#"
    INSERT INTO artist_list_seen (list_key, artist_key, item_key, section, role, role_words)
    SELECT :list_key, :artist_key, listed.value ->> 'key', listed.value ->> 'section',
           listed.value ->> 'role', listed.value ->> 'role_words'
    FROM json_each(:sections) AS listed
    WHERE true
    ON CONFLICT (list_key, artist_key, item_key, section, role, role_words) DO NOTHING
"#
);

coven::write!(
    StoreUnresolvedRoles(list_key: &'p str, artist_key: &'p str, roles: &'p str),
    r#"
    INSERT INTO artist_list_unresolved (list_key, artist_key, target, target_key, role, role_words)
    SELECT :list_key, :artist_key, role.value ->> 'target', role.value ->> 'target_key',
           role.value ->> 'role', role.value ->> 'role_words'
    FROM json_each(:roles) AS role
    WHERE true
    ON CONFLICT (list_key, artist_key, target, target_key, role, role_words) DO NOTHING
"#
);

coven::write!(
    DropResolvedRoles(list_key: &'p str, artist_key: &'p str, target: &'p str, resolved: &'p str),
    r#"
    DELETE FROM artist_list_unresolved
    WHERE list_key = :list_key AND artist_key = :artist_key AND target = :target
      AND target_key IN (SELECT done.value FROM json_each(:resolved) AS done)
"#
);

// The roles of a list still to resolve, forgotten as its read starts over.
coven::write!(
    ForgetUnresolvedRoles(list_key: &'p str, artist_key: &'p str),
    r#"
    DELETE FROM artist_list_unresolved
    WHERE list_key = :list_key AND artist_key = :artist_key
"#
);

// Where the next call of a list reads from, after a call that answered.
coven::write!(
    ReadListFrom(list_key: &'p str, artist_key: &'p str, from_position: u32, listed: bool),
    r#"
    UPDATE artist_list_queue
    SET from_position = :from_position, listed = :listed, next_at = 0, failure = NULL
    WHERE list_key = :list_key AND artist_key = :artist_key
"#
);

coven::write!(
    HoldList(list_key: &'p str, artist_key: &'p str, next_at: Option<i64>, failure: &'p str),
    r#"
    UPDATE artist_list_queue SET next_at = :next_at, failure = :failure
    WHERE list_key = :list_key AND artist_key = :artist_key
"#
);

// Whether a list has a role still to resolve.
coven::read!(
    HasUnresolvedRoles(list_key: String, artist_key: String) { waiting: bool },
    r#"
    SELECT EXISTS (
        SELECT 1 FROM artist_list_unresolved AS waiting
        WHERE waiting.list_key = :list_key AND waiting.artist_key = :artist_key
    ) AS waiting
"#
);

coven::write!(
    DropUnansweredSections(list_key: &'p str, artist_key: &'p str),
    r#"
    DELETE FROM artist_list_sections
    WHERE list_key = :list_key AND artist_key = :artist_key
      AND (item_key, section, role, role_words) NOT IN (
          SELECT answered.item_key, answered.section, answered.role, answered.role_words
          FROM artist_list_seen AS answered
          WHERE answered.list_key = :list_key AND answered.artist_key = :artist_key)
"#
);

coven::write!(
    DropUnlistedItems(list_key: &'p str, artist_key: &'p str),
    r#"
    DELETE FROM artist_list_items
    WHERE list_key = :list_key AND artist_key = :artist_key
      AND NOT EXISTS (
          SELECT 1 FROM artist_list_sections AS listed
          WHERE listed.list_key = artist_list_items.list_key
            AND listed.artist_key = artist_list_items.artist_key
            AND listed.item_key = artist_list_items.item_key)
"#
);

coven::write!(
    MarkListSaved(list_key: &'p str, artist_key: &'p str, saved_at: &'p str),
    r#"
    INSERT INTO artist_lists_saved (list_key, artist_key, saved_at)
    VALUES (:list_key, :artist_key, :saved_at)
    ON CONFLICT (list_key, artist_key) DO UPDATE SET saved_at = excluded.saved_at
"#
);

coven::write!(
    TakeListOff(list_key: &'p str, artist_key: &'p str),
    r#"
    DELETE FROM artist_list_queue WHERE list_key = :list_key AND artist_key = :artist_key
"#
);

coven::write!(
    ForgetListedSeen(list_key: &'p str, artist_key: &'p str),
    r#"
    DELETE FROM artist_list_seen WHERE list_key = :list_key AND artist_key = :artist_key
"#
);

/// A list on the queue as its followers see it: its key, its artist's and when
/// it is to be read on.
pub(super) type QueuedList = (String, String, Option<i64>);

/// A list to read on, as the queue holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ListStep {
    pub(super) list: ArtistList,
    pub(super) artist_key: String,
    /// Where the list's next call reads from.
    pub(super) from: u32,
    /// Whether the catalog has answered the whole list, and only its roles
    /// are left to resolve.
    pub(super) listed: bool,
}

/// The targets of one call that resolves roles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RoleTargets {
    pub(super) kind: RoleTargetKind,
    pub(super) targets: BTreeMap<String, Vec<CreditRole>>,
}

fn list_step(
    list_key: String,
    artist_key: String,
    from: u32,
    listed: bool,
) -> Result<ListStep, DbError> {
    let list = ArtistList::from_key(&list_key)
        .ok_or_else(|| DbError::unreadable("a queued list", list_key.clone()))?;
    Ok(ListStep { list, artist_key, from, listed })
}

/// The stored name of a kind of role target.
fn target_key_of(kind: RoleTargetKind) -> &'static str {
    match kind {
        RoleTargetKind::Release => "release",
        RoleTargetKind::Recording => "recording",
    }
}

/// An item as [`StoreListedItems`] reads it.
#[derive(serde::Serialize)]
struct ItemRow<'a> {
    key: &'a str,
    title: &'a str,
    year: Option<i32>,
    credit: Option<&'a str>,
    cover_url: Option<&'a str>,
    release_group: Option<&'a str>,
    discogs_master: Option<&'a str>,
    discogs_release: Option<&'a str>,
    part_of: Option<&'a str>,
}

/// A section as [`StoreListedSections`] reads it.
#[derive(serde::Serialize)]
struct SectionRow<'a> {
    key: &'a str,
    section: &'static str,
    role: &'static str,
    role_words: String,
}

/// A role to resolve as [`StoreUnresolvedRoles`] reads it.
#[derive(serde::Serialize)]
struct UnresolvedRow<'a> {
    target: &'static str,
    target_key: &'a str,
    role: &'static str,
    role_words: String,
}

/// The role columns of `role`, with the words of a role that has none empty.
fn role_columns(role: &CreditRole) -> (&'static str, String) {
    let columns = CreditedAs { role: role.clone(), qualifiers: Vec::new() }.columns();
    (columns.role, columns.role_words.unwrap_or_default())
}

fn json<T: serde::Serialize>(rows: &[T]) -> String {
    serde_json::to_string(rows).expect("list rows serialize as JSON")
}

/// Store `items` of the list `list_key` of `artist_key`, and note that the
/// read in progress answered them.
fn store_items_on(
    sql: &WriteContext<'_>,
    list_key: &str,
    artist_key: &str,
    items: &[ListedItem],
) -> Result<(), DbError> {
    let keys: Vec<String> = items
        .iter()
        .map(|item| match item {
            ListedItem::Album(album) => album.page.key(),
            ListedItem::Work(work) => work.id.clone(),
        })
        .collect();
    let mut rows = Vec::new();
    let mut sections = Vec::new();
    for (key, item) in keys.iter().zip(items) {
        let section = |section, (role, role_words)| SectionRow { key, section, role, role_words };
        match item {
            ListedItem::Work(work) => {
                rows.push(ItemRow {
                    key,
                    title: &work.title,
                    year: None,
                    credit: work.credit.as_deref(),
                    cover_url: None,
                    release_group: None,
                    discogs_master: None,
                    discogs_release: None,
                    part_of: work.part_of.as_deref(),
                });
                sections.push(section("works", ("", String::new())));
            }
            ListedItem::Album(album) => {
                let (master, release) = match &album.page {
                    AlbumPage::ReleaseGroup(_) => (None, None),
                    AlbumPage::Discogs { page: DiscogsPage::Master(id), .. } => {
                        (Some(id.as_str()), None)
                    }
                    AlbumPage::Discogs { page: DiscogsPage::Release(id), .. } => {
                        (None, Some(id.as_str()))
                    }
                };
                rows.push(ItemRow {
                    key,
                    title: &album.title,
                    year: album.year,
                    credit: album.credit.as_deref(),
                    cover_url: album.cover_url.as_deref(),
                    release_group: album.page.release_group(),
                    discogs_master: master,
                    discogs_release: release,
                    part_of: None,
                });
                sections.extend(album.sections.iter().map(|listed| match listed {
                    AlbumSection::Albums => section("albums", ("", String::new())),
                    AlbumSection::Role(role) => section("role", role_columns(role)),
                }));
            }
        }
    }
    let (rows, sections) = (json(&rows), json(&sections));
    sql.run(&StoreListedItemsParams { list_key, artist_key, items: &rows })?;
    sql.run(&StoreListedSectionsParams { list_key, artist_key, sections: &sections })?;
    sql.run(&MarkListedSeenParams { list_key, artist_key, sections: &sections })?;
    Ok(())
}

/// Mark the list saved and take it off the queue, once the catalog has
/// answered all of it: the rows an earlier read saved that this one did not
/// answer go.
fn finish_list_on(
    sql: &WriteContext<'_>,
    list_key: &str,
    artist_key: &str,
    saved_at: &str,
) -> Result<(), DbError> {
    sql.run(&DropUnansweredSectionsParams { list_key, artist_key })?;
    sql.run(&DropUnlistedItemsParams { list_key, artist_key })?;
    sql.run(&MarkListSavedParams { list_key, artist_key, saved_at })?;
    sql.run(&TakeListOffParams { list_key, artist_key })?;
    sql.run(&ForgetListedSeenParams { list_key, artist_key })?;
    sql.run(&DropEndedBatchesParams {})?;
    Ok(())
}

impl Records {
    /// Queue the lists of the person `person_id` that are not saved fresh.
    /// With `ask_now`, as when their page opens, the ones queued already are
    /// read on at once.
    pub(super) async fn queue_artist_lists(
        &self,
        person_id: &str,
        ask_now: bool,
    ) -> Result<(), DbError> {
        let person_id = person_id.to_owned();
        let now = self.store.now_utc();
        let queued_at = now.to_rfc3339();
        let stale_before = (now - FRESH_FOR).to_rfc3339();
        self.store
            .write(move |sql| {
                // A batch that a change of the people's records ended is gone
                // before a list joins it.
                sql.run(&DropEndedBatchesParams {})?;
                sql.run(&QueueArtistListsParams {
                    person_id: &person_id,
                    queued_at: &queued_at,
                    stale_before: &stale_before,
                    ask_now,
                })?;
                Ok(())
            })
            .await
    }

    /// The list to read on now: the first of the first of `pages` who has one,
    /// else the one queued first. With it, whether a person of `pages` links
    /// its artist.
    pub(super) async fn next_list_step(
        &self,
        pages: &[String],
        now: i64,
    ) -> Result<Option<(ListStep, bool)>, DbError> {
        let pages = (!pages.is_empty())
            .then(|| serde_json::to_string(pages).expect("ids serialize as JSON"));
        self.store
            .read_coven(move |sql| {
                if let Some(pages) = pages {
                    let statement = NextListOnPagesParams { pages, now };
                    if let Some(row) = bae_store::statement_optional(&sql, &statement)? {
                        let step =
                            list_step(row.list_key, row.artist_key, row.from_position, row.listed)?;
                        return Ok(Some((step, true)));
                    }
                }
                bae_store::statement_optional(&sql, &NextListQueuedParams { now })?
                    .map(|row| {
                        list_step(row.list_key, row.artist_key, row.from_position, row.listed)
                            .map(|step| (step, false))
                    })
                    .transpose()
            })
            .await
    }

    /// Follow the lists on the queue.
    pub(super) fn follow_list_queue(&self) -> coven::LiveQuery<Vec<QueuedList>, DbError> {
        self.store.subscribe(QueuedListsParams {}).process(|rows| {
            Ok(rows.into_iter().map(|row| (row.list_key, row.artist_key, row.next_at)).collect())
        })
    }

    /// When the soonest list waiting after `now` is to be read on.
    pub(super) async fn soonest_list_retry(&self, now: i64) -> Result<Option<i64>, DbError> {
        self.store
            .read_coven(move |sql| {
                Ok(bae_store::statement_optional(&sql, &SoonestListRetryParams { now })?
                    .and_then(|row| row.next_at))
            })
            .await
    }

    /// The roles of `step`'s list that the next call resolves, at most
    /// `targets` releases or recordings; none when none waits.
    pub(super) async fn unresolved_roles(
        &self,
        step: &ListStep,
        targets: usize,
    ) -> Result<Option<RoleTargets>, DbError> {
        let statement = UnresolvedRolesParams {
            list_key: step.list.key().to_string(),
            artist_key: step.artist_key.clone(),
            targets: i64::try_from(targets).unwrap_or(i64::MAX),
        };
        let rows = self.store.read_rows(statement).await?;
        let mut kind = None;
        let mut roles: BTreeMap<String, Vec<CreditRole>> = BTreeMap::new();
        for row in rows {
            kind = Some(match row.target.as_str() {
                "release" => RoleTargetKind::Release,
                "recording" => RoleTargetKind::Recording,
                other => return Err(DbError::unreadable("a role's target", other.to_string())),
            });
            let words = (!row.role_words.is_empty()).then_some(row.role_words);
            let credited = CreditedAs::from_columns(&row.role, words, "[]")
                .map_err(|error| DbError::unreadable("a role to resolve", error))?;
            roles.entry(row.target_key).or_default().push(credited.role);
        }
        Ok(kind.map(|kind| RoleTargets { kind, targets: roles }))
    }

    /// Store what a call of `step`'s list answered, with where the next one
    /// reads from, and mark the list saved when nothing is left of it.
    pub(super) async fn store_list_read(
        &self,
        step: &ListStep,
        read: ListRead,
    ) -> Result<(), DbError> {
        let step = step.clone();
        let saved_at = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| -> Result<(), DbError> {
                let list_key = step.list.key();
                let artist_key = step.artist_key.as_str();
                store_items_on(&sql, list_key, artist_key, &read.items)?;
                let unresolved: Vec<UnresolvedRow<'_>> = read
                    .unresolved
                    .iter()
                    .map(|UnresolvedRole { kind, id, role }| {
                        let (role, role_words) = role_columns(role);
                        UnresolvedRow {
                            target: target_key_of(*kind),
                            target_key: id,
                            role,
                            role_words,
                        }
                    })
                    .collect();
                sql.run(&StoreUnresolvedRolesParams {
                    list_key,
                    artist_key,
                    roles: &json(&unresolved),
                })?;
                let entries = Some(read.entries);
                let (from_position, listed, entries) = match read.next {
                    ListNext::Done => (step.from, true, entries),
                    ListNext::From(next) => (next, false, entries),
                    ListNext::Start => {
                        sql.run(&ForgetListedSeenParams { list_key, artist_key })?;
                        sql.run(&ForgetUnresolvedRolesParams { list_key, artist_key })?;
                        (0, false, None)
                    }
                };
                sql.run(&CountListParams {
                    list_key,
                    artist_key,
                    total: entries.map(|entries| entries.total),
                    fetched: entries.map_or(0, |entries| entries.fetched),
                })?;
                sql.run(&ReadListFromParams { list_key, artist_key, from_position, listed })?;
                if listed && !has_unresolved_on(&sql, list_key, artist_key)? {
                    finish_list_on(&sql, list_key, artist_key, &saved_at)?;
                }
                Ok(())
            })
            .await
    }

    /// Store the albums the targets of `resolved` are on, and mark the list
    /// saved when none is left to resolve.
    pub(super) async fn store_resolved_roles(
        &self,
        step: &ListStep,
        resolved: RoleTargets,
        items: Vec<ListedItem>,
    ) -> Result<(), DbError> {
        let step = step.clone();
        let saved_at = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| -> Result<(), DbError> {
                let list_key = step.list.key();
                let artist_key = step.artist_key.as_str();
                store_items_on(&sql, list_key, artist_key, &items)?;
                let ids: Vec<&String> = resolved.targets.keys().collect();
                sql.run(&DropResolvedRolesParams {
                    list_key,
                    artist_key,
                    target: target_key_of(resolved.kind),
                    resolved: &json(&ids),
                })?;
                sql.run(&ReadListFromParams {
                    list_key,
                    artist_key,
                    from_position: step.from,
                    listed: true,
                })?;
                sql.run(&CountResolvedRolesParams { list_key, artist_key })?;
                if !has_unresolved_on(&sql, list_key, artist_key)? {
                    finish_list_on(&sql, list_key, artist_key, &saved_at)?;
                }
                Ok(())
            })
            .await
    }

    /// Mark `step`'s list saved, which the catalog has answered whole and which
    /// has no role left to resolve.
    pub(super) async fn finish_list(&self, step: &ListStep) -> Result<(), DbError> {
        let step = step.clone();
        let saved_at = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| finish_list_on(&sql, step.list.key(), &step.artist_key, &saved_at))
            .await
    }

    /// Hold `step`'s list back after a call of it failed with `failure`: read
    /// on at `next_at`, or, with none, when a page that shows it opens.
    pub(super) async fn hold_list(
        &self,
        step: &ListStep,
        next_at: Option<i64>,
        failure: ListFailure,
    ) -> Result<(), DbError> {
        let step = step.clone();
        self.store
            .write(move |sql| {
                sql.run(&HoldListParams {
                    list_key: step.list.key(),
                    artist_key: &step.artist_key,
                    next_at,
                    failure: failure.key(),
                })?;
                sql.run(&DropEndedBatchesParams {})?;
                Ok(())
            })
            .await
    }

    /// Read each queued list on at once, as the library's opening does.
    pub(super) async fn read_every_list_now(&self) -> Result<(), DbError> {
        self.store
            .write(|sql| {
                sql.run(&ReadEveryListNowParams {})?;
                Ok(())
            })
            .await
    }
}

// Where each queued list stands, for a test that waits for its reading.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    QueuedListProgress { list_key: String, from_position: u32, failure: Option<String> },
    r#"
    SELECT queued.list_key, queued.from_position, queued.failure
    FROM artist_list_queue AS queued
    ORDER BY queued.list_key
"#
);

// The titles a list has stored, for a test.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    ListedTitles(list_key: String) { title: String },
    r#"
    SELECT item.title FROM artist_list_items AS item
    WHERE item.list_key = :list_key
    ORDER BY item.title
"#
);

#[cfg(any(test, feature = "test-utils"))]
impl Records {
    /// The titles the list `list` has stored.
    pub async fn listed_titles_for_test(&self, list: ArtistList) -> Vec<String> {
        let statement = ListedTitlesParams { list_key: list.key().to_string() };
        let rows = self.store.read_rows(statement).await.expect("the list reads");
        rows.into_iter().map(|row| row.title).collect()
    }

    /// Wait until the queued lists, each with where it is read from and why its
    /// last call failed, satisfy `reached`.
    pub async fn artist_lists_until_for_test(
        &self,
        reached: impl Fn(&[(ArtistList, u32, Option<String>)]) -> bool,
    ) {
        let query = self.store.subscribe(QueuedListProgressParams {}).process(|rows| {
            rows.into_iter()
                .map(|row| {
                    let list = ArtistList::from_key(&row.list_key).ok_or_else(|| {
                        DbError::unreadable("a queued list", row.list_key.clone())
                    })?;
                    Ok((list, row.from_position, row.failure))
                })
                .collect::<Result<Vec<_>, DbError>>()
        });
        let mut queue = self.store.results(query);
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                let rows = queue.next().await.expect("the queue is followed");
                if reached(&rows.expect("the queue reads")) {
                    return;
                }
            }
        })
        .await
        .expect("the lists reach the state");
    }

    /// Save `items` as the whole of the list `list` of the catalog artist
    /// `artist_key`, through the write that stores a catalog's last page.
    pub async fn save_artist_list_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        items: Vec<ListedItem>,
    ) -> Result<(), DbError> {
        let total = u32::try_from(items.len()).expect("a test lists few items");
        let entries = ListEntries { total, fetched: total };
        let read = ListRead { items, unresolved: Vec::new(), next: ListNext::Done, entries };
        self.store_list_read_for_test(list, artist_key, read).await
    }

    /// Store `read` as what a call of the list `list` of `artist_key` from its
    /// start answered.
    pub async fn store_list_read_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        read: ListRead,
    ) -> Result<(), DbError> {
        self.store_list_read(&step_for_test(list, artist_key), read).await
    }

    /// Resolve at most `targets` of the roles the list `list` of `artist_key`
    /// waits on, to `items`.
    pub async fn resolve_roles_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        targets: usize,
        items: Vec<ListedItem>,
    ) -> Result<(), DbError> {
        let step = step_for_test(list, artist_key);
        let waiting = self.unresolved_roles(&step, targets).await?.expect("a role waits");
        self.store_resolved_roles(&step, waiting, items).await
    }

    /// Queue the lists of `person_id`, as their page's opening does.
    pub async fn queue_artist_lists_for_test(&self, person_id: &str) -> Result<(), DbError> {
        self.queue_artist_lists(person_id, true).await
    }

    /// Hold the queued list `list` of `artist_key` back as unreachable until
    /// `next_at`, or, with `needs_key`, as one whose catalog asks for a key.
    pub async fn hold_artist_list_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        next_at: Option<i64>,
        needs_key: bool,
    ) -> Result<(), DbError> {
        let failure = if needs_key { ListFailure::NeedsKey } else { ListFailure::Unreachable };
        self.hold_list(&step_for_test(list, artist_key), next_at, failure).await
    }

    /// Read each queued list on at once, as the library's opening does.
    pub async fn read_every_list_now_for_test(&self) -> Result<(), DbError> {
        self.read_every_list_now().await
    }
}

/// The step that reads the list `list` of `artist_key` from its start.
#[cfg(any(test, feature = "test-utils"))]
fn step_for_test(list: ArtistList, artist_key: &str) -> ListStep {
    ListStep { list, artist_key: artist_key.to_owned(), from: 0, listed: false }
}

fn has_unresolved_on(
    sql: &impl bae_store::ReadStatements,
    list_key: &str,
    artist_key: &str,
) -> Result<bool, DbError> {
    let statement = HasUnresolvedRolesParams {
        list_key: list_key.to_owned(),
        artist_key: artist_key.to_owned(),
    };
    Ok(bae_store::statement_row(sql, &statement)?.waiting)
}

/// Why a call of a list failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ListFailure {
    /// The catalog could not be reached, or answered with an error.
    Unreachable,
    /// The catalog asks for a key, which this device has none of or which the
    /// catalog refused.
    NeedsKey,
}

impl ListFailure {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Unreachable => "unreachable",
            Self::NeedsKey => "needs_key",
        }
    }
}

#[cfg(test)]
#[path = "artist_lists_tests.rs"]
mod tests;
