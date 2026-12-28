//! The albums of a person page's *Albums* and role sections (§2.3): each
//! section's cards, as the album grid shows them, read in windows, counts and
//! positions in year order.

use crate::reads::person_page::SectionWindow;
use crate::types::BridgeAlbumAppearance;
use bae_bridge_shared::reads::album_card::AlbumGridCard;
use bae_store::list_windows::{sql_bound, window_with_start, OrderKey, SortValue, WindowWithStart};
use bae_store::query::to_u64;
use bae_store::{
    exactly_one, statement_optional, DbError, ListWindow, ReadContext, Store, WindowRead,
};
use bae_types::credit_role::{CreditColumns, CreditedAs};
use bae_views::person_page::PersonSectionKind;

// The albums of one section of a person's page, for the artist `artist` shows
// as: with no `role`, the albums its credits list, else the albums it holds
// `role` with `role_words` on. The section's order is the album grid's by
// year, an unknown year last, then title and id. Each arm reads only when its
// `role` test holds.
coven::fragment!(
    PersonSectionAlbum complete(artist: String, role: Option<String>, role_words: Option<String>) {
        member_album: sql
    },
    r#"
    SELECT link.album_id AS member_album
    FROM @bae_views::fragments::AlbumPersonLink AS link
    WHERE :role IS NULL
      AND link.person_id = (
          SELECT shown.shown_person_id
          FROM @bae_records::records::browse_fragments::ShownPerson AS shown
          WHERE shown.person_id = :artist)
    UNION ALL
    SELECT held.held_album
    FROM @bae_records::records::person_role_fragments::PersonRoleCredit(holders: (
             SELECT shown.shown_person_id AS person_id
             FROM @bae_records::records::browse_fragments::ShownPerson AS shown
             WHERE :role IS NOT NULL AND shown.person_id = :artist)) AS held
    WHERE held.held_role = :role
      AND held.held_role_words IS :role_words
"#
);

/// The stored role a section lists.
pub(crate) fn selected_role(kind: &PersonSectionKind) -> Option<CreditColumns> {
    match kind {
        PersonSectionKind::Role(role) => {
            Some(CreditedAs { role: role.clone(), qualifiers: Vec::new() }.columns())
        }
        PersonSectionKind::Albums
        | PersonSectionKind::Works
        | PersonSectionKind::Members
        | PersonSectionKind::MemberOf => None,
    }
}

/// Bind the selected role's stored columns together.
pub(crate) fn role_parameters(role: Option<&CreditColumns>) -> (Option<String>, Option<String>) {
    match role {
        Some(role) => (Some(role.role.to_string()), role.role_words.clone()),
        None => (None, None),
    }
}

// The cards of a person's section at or after a key of its order, at most
// `limit`, each with its key. `listing` picks the window's albums, so SQLite
// reads the cards of those alone.
coven::read!(
    PersonAlbumWindow(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue },
    r#"
    SELECT listing.sort_year AS order_key_0,
           listing.title_sort_key AS order_key_1,
           listing.album_id AS order_key_2,
           card.*
    FROM (SELECT listed.sort_year, listed.title_sort_key, listed.album_id
          FROM @crate::reads::person_albums::PersonSectionAlbum(
                   artist: :artist, role: :role, role_words: :role_words) AS member
          JOIN @bae_views::fragments::AlbumListing AS listed
            ON listed.album_id = member.member_album
          WHERE (listed.sort_year, listed.title_sort_key, listed.album_id)
                >= (:order_key_0, :order_key_1, :order_key_2)
          ORDER BY listed.sort_year, listed.title_sort_key, listed.album_id
          LIMIT :limit) AS listing
    CROSS JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS card
            ON card.summary_album_id = listing.album_id
    ORDER BY listing.sort_year, listing.title_sort_key, listing.album_id
    LIMIT :limit
"#
);

// [`PersonAlbumWindow`] from the section's top.
coven::read!(
    PersonAlbumTop(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue },
    r#"
    SELECT listing.sort_year AS order_key_0,
           listing.title_sort_key AS order_key_1,
           listing.album_id AS order_key_2,
           card.*
    FROM (SELECT listed.sort_year, listed.title_sort_key, listed.album_id
          FROM @crate::reads::person_albums::PersonSectionAlbum(
                   artist: :artist, role: :role, role_words: :role_words) AS member
          JOIN @bae_views::fragments::AlbumListing AS listed
            ON listed.album_id = member.member_album
          ORDER BY listed.sort_year, listed.title_sort_key, listed.album_id
          LIMIT :limit) AS listing
    CROSS JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS card
            ON card.summary_album_id = listing.album_id
    ORDER BY listing.sort_year, listing.title_sort_key, listing.album_id
    LIMIT :limit
"#
);

// How many albums a person's section lists, one row.
coven::fragment!(
    SectionAlbumCount complete(artist: String, role: Option<String>, role_words: Option<String>) {
        entries: sql
    },
    r#"
    SELECT COUNT(*) AS entries
    FROM @crate::reads::person_albums::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN @bae_views::fragments::AlbumListing AS listing ON listing.album_id = member.member_album
"#
);

// [`SectionAlbumCount`] as a statement of its own.
coven::read!(
    PersonAlbumCount(artist: String, role: Option<String>, role_words: Option<String>) { entries: i64 },
    r#"
    SELECT counted.entries
    FROM @crate::reads::person_albums::SectionAlbumCount(artist: :artist, role: :role, role_words: :role_words) AS counted
"#
);

// How many albums of a person's section come before a key of its order.
coven::read!(
    PersonAlbumsBefore(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @crate::reads::person_albums::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN @bae_views::fragments::AlbumListing AS listing ON listing.album_id = member.member_album
    WHERE (listing.sort_year, listing.title_sort_key, listing.album_id)
          < (:order_key_0, :order_key_1, :order_key_2)
"#
);

// The key of the album at the place `index` of a person's section, or of its
// last when the section ends before it.
coven::read!(
    PersonAlbumKeyAt(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        index: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue },
    r#"
    SELECT listing.sort_year AS order_key_0,
           listing.title_sort_key AS order_key_1,
           listing.album_id AS order_key_2
    FROM @crate::reads::person_albums::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN @bae_views::fragments::AlbumListing AS listing ON listing.album_id = member.member_album
    ORDER BY listing.sort_year, listing.title_sort_key, listing.album_id
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*)
         FROM @crate::reads::person_albums::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS counted
         JOIN @bae_views::fragments::AlbumListing AS listed ON listed.album_id = counted.member_album) - 1)
"#
);

/// Follow one window of the albums of the section of `artist`'s page that
/// `kind` names, an *Albums* or a role section: the rows from a key of its
/// order on, and, on the same snapshot, how many albums the section lists.
pub(crate) fn subscribe_person_album_window(
    store: &Store,
    artist: &str,
    kind: &PersonSectionKind,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, SectionWindow<BridgeAlbumAppearance>, DbError> {
    let artist = artist.to_string();
    let role = selected_role(kind);
    store
        .subscribe_reconfigurable(initial, move |window| {
            let rows = person_album_window_read(&artist, role.as_ref(), window)?;
            Ok(coven::Both(rows, person_album_count_read(&artist, role.as_ref())))
        })
        .process(|window, (read, count)| {
            let entries = exactly_one::<PersonAlbumCountParams, _>(count)?.entries;
            let read = WindowRead::of(window, read, |(card, key)| Ok((card.record()?, key)))?;
            SectionWindow::of(read, entries)
        })
}

/// Follow how many albums the section `kind` of `artist`'s page lists.
pub fn subscribe_person_album_count(
    store: &Store,
    artist: &str,
    kind: &PersonSectionKind,
) -> coven::LiveQuery<u64, DbError> {
    store
        .subscribe_row(person_album_count_read(artist, selected_role(kind).as_ref()))
        .process(|row| to_u64(row.entries, "a count"))
}

/// The read of how many albums an album section lists.
fn person_album_count_read(artist: &str, role: Option<&CreditColumns>) -> PersonAlbumCountParams {
    let (role, role_words) = role_parameters(role);
    PersonAlbumCountParams { artist: artist.to_string(), role, role_words }
}

/// The key of the album at `position` of the section `kind`, or of its last
/// when it ends before it; `None` for an empty section.
pub(crate) async fn person_album_key_at(
    store: &Store,
    artist: &str,
    kind: &PersonSectionKind,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let (artist, kind) = (artist.to_string(), kind.clone());
    store.read(move |sql| person_album_key_at_on(&sql, &artist, &kind, position)).await
}

/// [`person_album_key_at`] on a read's snapshot.
pub(crate) fn person_album_key_at_on(
    sql: &ReadContext<'_>,
    artist: &str,
    kind: &PersonSectionKind,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let (role, role_words) = role_parameters(selected_role(kind).as_ref());
    let statement = PersonAlbumKeyAtParams {
        artist: artist.to_string(),
        role,
        role_words,
        index: sql_bound(position),
    };
    Ok(statement_optional(sql, &statement)?
        .map(|row| OrderKey::new(vec![row.order_key_0, row.order_key_1, row.order_key_2])))
}

/// The read of how many rows the section `kind` of `artist`'s page lists and
/// how many albums they show, as a list of parts reads them.
pub(crate) fn person_album_total_read(
    artist: &str,
    kind: &PersonSectionKind,
) -> coven::ReadAs<(i64, i64)> {
    coven::ReadAs::new(person_album_count_read(artist, selected_role(kind).as_ref()), |row| {
        (row.entries, row.entries)
    })
}

/// How many albums the section `kind` of `artist`'s page lists, on a read's
/// snapshot.
pub(crate) fn person_album_count_on(
    sql: &ReadContext<'_>,
    artist: &str,
    kind: &PersonSectionKind,
) -> Result<i64, DbError> {
    let statement = person_album_count_read(artist, selected_role(kind).as_ref());
    Ok(bae_store::statement_row(sql, &statement)?.entries)
}

/// The read of the cards in `window` of the section `kind` of `artist`'s page,
/// each made a row by `entry`, with its key.
pub(crate) fn person_album_entries_read<Entry: 'static>(
    artist: &str,
    kind: &PersonSectionKind,
    window: &ListWindow,
    entry: fn(AlbumGridCard) -> Entry,
) -> Result<coven::ReadAs<(Entry, OrderKey)>, DbError> {
    person_album_rows_read(artist, selected_role(kind).as_ref(), window, entry)
}

/// The read of how many albums of the section `kind` of `artist`'s page come
/// before the key `key`.
pub(crate) fn person_album_before_read(
    artist: &str,
    kind: &PersonSectionKind,
    key: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    let [order_key_0, order_key_1, order_key_2] = album_key_values(key)?;
    let (role, role_words) = role_parameters(selected_role(kind).as_ref());
    let statement = PersonAlbumsBeforeParams {
        artist: artist.to_string(),
        role,
        role_words,
        order_key_0,
        order_key_1,
        order_key_2,
    };
    Ok(coven::ReadAs::new(statement, |row| row.entries))
}

/// The three values an album section's order `key` holds.
fn album_key_values(key: &OrderKey) -> Result<[SortValue; 3], DbError> {
    key.values_array()
        .ok_or_else(|| DbError::unreadable("a person page's album key", key.values().len()))
}

/// The read of the `window` of an album section: its cards, and how many of
/// the section's albums come before its key.
fn person_album_window_read(
    artist: &str,
    role: Option<&CreditColumns>,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<(AlbumGridCard, OrderKey)>>, DbError> {
    let rows = person_album_rows_read(artist, role, window, std::convert::identity)?;
    window_with_start(window, rows, |key| {
        let [order_key_0, order_key_1, order_key_2] = album_key_values(key)?;
        let (role, role_words) = role_parameters(role);
        let statement = PersonAlbumsBeforeParams {
            artist: artist.to_string(),
            role,
            role_words,
            order_key_0,
            order_key_1,
            order_key_2,
        };
        Ok(coven::ReadAs::new(statement, |row| row.entries))
    })
}

/// The read of the cards in `window` of an album section, each with its key.
fn person_album_rows_read<Entry: 'static>(
    artist: &str,
    role: Option<&CreditColumns>,
    window: &ListWindow,
    entry: fn(AlbumGridCard) -> Entry,
) -> Result<coven::ReadAs<(Entry, OrderKey)>, DbError> {
    let artist = artist.to_string();
    let (role, role_words) = role_parameters(role);
    let limit = sql_bound(window.limit);
    Ok(match &window.from {
        None => coven::ReadAs::new(
            PersonAlbumTopParams { artist, role, role_words, limit },
            move |row| {
                let key = OrderKey::new(vec![row.order_key_0, row.order_key_1, row.order_key_2]);
                (entry(row.card), key)
            },
        ),
        Some(from) => {
            let [order_key_0, order_key_1, order_key_2] = album_key_values(from)?;
            coven::ReadAs::new(
                PersonAlbumWindowParams {
                    artist,
                    role,
                    role_words,
                    order_key_0,
                    order_key_1,
                    order_key_2,
                    limit,
                },
                move |row| {
                    let key =
                        OrderKey::new(vec![row.order_key_0, row.order_key_1, row.order_key_2]);
                    (entry(row.card), key)
                },
            )
        }
    })
}

#[cfg(test)]
#[path = "person_albums_tests.rs"]
mod tests;
