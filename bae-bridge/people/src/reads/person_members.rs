//! The *Members* and *Member of* sections of a person's page (§2.3): the
//! people a band has as members, or the bands a person is a member of, each
//! row a person with their picture, their name and what they play. A section
//! lists its people by name, then id, as keyed windows like the other lists
//! of a page, and its length counts them.

use crate::reads::person_page::SectionWindow;
use crate::reads::person_text::discogs_record_page;
use bae_records::records::person_members::PersonMembershipEntry;
use bae_store::list_windows::{sql_bound, window_with_start, OrderKey, SortValue, WindowWithStart};
use bae_store::query::to_u64;
use bae_store::{exactly_one, statement_optional, DbError, ListWindow, Store, WindowRead};

/// Which people a membership section lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MembershipSide {
    /// *Members*: the members of the band the page is of.
    Members,
    /// *Member of*: the bands the person the page is of is a member of.
    MemberOf,
}

impl MembershipSide {
    /// Whether the page's person is the band, and the section lists members.
    fn as_band(self) -> bool {
        self == Self::Members
    }
}

// Each person of a membership section of the page of the artist `artist`, with
// the version of their main picture and what they play, and the sort key of
// their name, which the section orders them by.
coven::fragment!(
    ListedPersonMember(artist: String, as_band: bool) {
        member_sort_key: sql,
        version: Option<String>,
    }
    record BridgePersonMember {
        person_id,
        name,
        picture: Option<bae_bridge_shared::BridgeImageRef> =
            bae_bridge_shared::reads::person_image(person_id, version),
        instruments: Vec<String> = crate::reads::person_members::instruments(entry)?,
    },
    r#"
    SELECT entry.entry_sort_key AS member_sort_key, artist.person_id, artist.name, image.version,
           entry.*
    FROM @bae_records::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = entry.entry_person
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = entry.entry_person
"#
);

// The people of a membership section from a key of its order on, at most
// `limit`, each with its key: the name's sort key, then the artist's id.
coven::read!(
    PersonMemberWindow(
        artist: String,
        as_band: bool,
        order_key_0: SortValue,
        order_key_1: SortValue,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue },
    r#"
    SELECT shown.member_sort_key AS order_key_0, shown.person_id AS order_key_1, shown.*
    FROM @crate::reads::person_members::ListedPersonMember(artist: :artist, as_band: :as_band) AS shown
    WHERE (shown.member_sort_key, shown.person_id) >= (:order_key_0, :order_key_1)
    ORDER BY shown.member_sort_key, shown.person_id
    LIMIT :limit
"#
);

// [`PersonMemberWindow`] from the section's top.
coven::read!(
    PersonMemberTop(artist: String, as_band: bool, limit: i64)
        { order_key_0: SortValue, order_key_1: SortValue },
    r#"
    SELECT shown.member_sort_key AS order_key_0, shown.person_id AS order_key_1, shown.*
    FROM @crate::reads::person_members::ListedPersonMember(artist: :artist, as_band: :as_band) AS shown
    ORDER BY shown.member_sort_key, shown.person_id
    LIMIT :limit
"#
);

// The Discogs record the artist `artist` shows as links, and whether Discogs
// named a membership among the first `shown` people of a membership section of
// their page, and among all of its people. No row for an artist the library
// doesn't hold.
coven::read!(
    PersonMembersNamedBy(artist: String, as_band: bool, shown: i64) {
        discogs_artist_id: Option<String>,
        among_shown: bool,
        among_all: bool,
    },
    r#"
    SELECT named.discogs_artist_id,
           EXISTS (SELECT 1
                   FROM (SELECT entry.entry_from_discogs
                         FROM @bae_records::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS entry
                         ORDER BY entry.entry_sort_key, entry.entry_person
                         LIMIT :shown) AS first
                   WHERE first.entry_from_discogs) AS among_shown,
           EXISTS (SELECT 1
                   FROM @bae_records::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS entry
                   WHERE entry.entry_from_discogs) AS among_all
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @bae_records::records::browse_fragments::PersonRecord AS named
      ON named.person_id = asked.shown_person_id
    WHERE asked.person_id = :artist
"#
);

// How many people a membership section lists.
coven::read!(
    PersonMemberCount(artist: String, as_band: bool) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_records::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS entry
"#
);

// How many people of a membership section come before a key of its order.
coven::read!(
    PersonMembersBefore(
        artist: String,
        as_band: bool,
        order_key_0: SortValue,
        order_key_1: SortValue
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_records::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    WHERE (entry.entry_sort_key, entry.entry_person) < (:order_key_0, :order_key_1)
"#
);

// The key of the person at the place `index` of a membership section, or of
// its last when the section ends before it.
coven::read!(
    PersonMemberKeyAt(artist: String, as_band: bool, index: i64)
        { order_key_0: SortValue, order_key_1: SortValue },
    r#"
    SELECT entry.entry_sort_key AS order_key_0, entry.entry_person AS order_key_1
    FROM @bae_records::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    ORDER BY entry.entry_sort_key, entry.entry_person
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*)
         FROM @bae_records::records::person_members::PersonMembershipEntry(artist: :artist, as_band: :as_band) AS counted) - 1)
"#
);

/// What the member of `entry` plays in the band.
pub(crate) fn instruments(entry: PersonMembershipEntry) -> Result<Vec<String>, DbError> {
    entry.into_instruments()
}

/// One window of a membership section, with what the section's notice opens.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PersonMemberSectionWindow {
    pub(crate) section: SectionWindow<BridgePersonMember>,
    /// The page of the person's Discogs record, when Discogs named a
    /// membership the person's page shows in the section.
    pub(crate) discogs_page: Option<url::Url>,
    /// The same for the section's whole list, which See all shows.
    pub(crate) see_all_discogs_page: Option<url::Url>,
}

/// Follow one window of the membership section `side` of `artist`'s page: the
/// rows from a key of its order on, and, on the same snapshot, how many people
/// the section lists and where its Discogs notice leads.
pub(crate) fn subscribe_person_member_window(
    store: &Store,
    artist: &str,
    side: MembershipSide,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, PersonMemberSectionWindow, DbError> {
    let artist = artist.to_string();
    store
        .subscribe_reconfigurable(initial, move |window| {
            let rows = person_member_window_read(&artist, side, window)?;
            let named_by = PersonMembersNamedByParams {
                artist: artist.clone(),
                as_band: side.as_band(),
                shown: crate::reads::person_page::ROWS_SHOWN,
            };
            Ok(coven::Both(coven::Both(rows, person_member_count_read(&artist, side)), named_by))
        })
        .process(|window, ((read, count), named_by)| {
            let entries = exactly_one::<PersonMemberCountParams, _>(count)?.entries;
            let read = WindowRead::of(window, read, |(shown, key)| Ok((shown.record()?, key)))?;
            let section = SectionWindow::of(read, entries)?;
            // No row for a person the library no longer holds, whose section
            // is empty.
            let named_by = named_by.into_iter().next();
            let page = |shows_discogs: fn(&PersonMembersNamedByRow) -> bool| {
                named_by
                    .as_ref()
                    .filter(|row| shows_discogs(row))
                    .and_then(|row| row.discogs_artist_id.as_deref())
                    .map(discogs_record_page)
                    .transpose()
            };
            Ok(PersonMemberSectionWindow {
                section,
                discogs_page: page(|row| row.among_shown)?,
                see_all_discogs_page: page(|row| row.among_all)?,
            })
        })
}

/// Follow how many people the membership section `side` of `artist`'s page
/// lists.
pub(crate) fn subscribe_person_member_count(
    store: &Store,
    artist: &str,
    side: MembershipSide,
) -> coven::LiveQuery<u64, DbError> {
    store
        .subscribe_row(person_member_count_read(artist, side))
        .process(|row| to_u64(row.entries, "a count"))
}

/// The read of how many people a membership section lists.
fn person_member_count_read(artist: &str, side: MembershipSide) -> PersonMemberCountParams {
    PersonMemberCountParams { artist: artist.to_string(), as_band: side.as_band() }
}

/// The key of the person at `position` of the membership section `side`, or of
/// its last when it ends before it; `None` for an empty section.
pub(crate) async fn person_member_key_at(
    store: &Store,
    artist: &str,
    side: MembershipSide,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let statement = PersonMemberKeyAtParams {
        artist: artist.to_string(),
        as_band: side.as_band(),
        index: sql_bound(position),
    };
    store
        .read(move |sql| {
            Ok(statement_optional(&sql, &statement)?
                .map(|row| OrderKey::new(vec![row.order_key_0, row.order_key_1])))
        })
        .await
}

/// The two values a membership section's order `key` holds.
fn member_key_values(key: &OrderKey) -> Result<[SortValue; 2], DbError> {
    key.values_array()
        .ok_or_else(|| DbError::unreadable("a person page's membership key", key.values().len()))
}

/// The read of the `window` of a membership section: its people, and how many
/// of the section's people come before its key.
fn person_member_window_read(
    artist: &str,
    side: MembershipSide,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<(ListedPersonMember, OrderKey)>>, DbError> {
    let rows = person_member_rows_read(artist, side, window)?;
    window_with_start(window, rows, |key| {
        let [order_key_0, order_key_1] = member_key_values(key)?;
        let statement = PersonMembersBeforeParams {
            artist: artist.to_string(),
            as_band: side.as_band(),
            order_key_0,
            order_key_1,
        };
        Ok(coven::ReadAs::new(statement, |row| row.entries))
    })
}

/// The read of the people in `window` of a membership section, each with their
/// key.
fn person_member_rows_read(
    artist: &str,
    side: MembershipSide,
    window: &ListWindow,
) -> Result<coven::ReadAs<(ListedPersonMember, OrderKey)>, DbError> {
    let (artist, as_band) = (artist.to_string(), side.as_band());
    let limit = sql_bound(window.limit);
    Ok(match &window.from {
        None => coven::ReadAs::new(PersonMemberTopParams { artist, as_band, limit }, |row| {
            (row.shown, OrderKey::new(vec![row.order_key_0, row.order_key_1]))
        }),
        Some(from) => {
            let [order_key_0, order_key_1] = member_key_values(from)?;
            coven::ReadAs::new(
                PersonMemberWindowParams { artist, as_band, order_key_0, order_key_1, limit },
                |row| (row.shown, OrderKey::new(vec![row.order_key_0, row.order_key_1])),
            )
        }
    })
}

#[cfg(test)]
#[path = "person_members_tests.rs"]
mod tests;
