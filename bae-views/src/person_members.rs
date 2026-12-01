//! The *Members* and *Member of* sections of a person's page (§2.3): the
//! people a band has as members, or the bands a person is a member of, each
//! row a person with their picture, their name and what they play. A section
//! lists its people by name, then id, as keyed windows like the other lists
//! of a page, and its length counts them.

use super::*;
use bae_records::records::artist_members::ArtistMembershipEntry;
use bae_records::records::browse_fragments::ArtistRecord;
use bae_records::records::files::ArtistImageVersion;
use bae_store::list_windows::SortValue;
use bae_store::statement_optional;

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

/// One row of a membership section.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonMember {
    /// The member, or the band, as the artist it shows as.
    pub artist: DbArtist,
    /// The main picture; `None` when the person has none or its file has no
    /// version yet.
    pub picture: Option<bae_records::ImageRef>,
    /// What the member plays in the band, in alphabetical order; empty when
    /// no catalog says.
    pub instruments: Vec<String>,
}

// The people of a membership section from a key of its order on, at most
// `limit`, each with its key: the name's sort key, then the artist's id.
coven::read!(
    writer PersonMemberWindow(
        artist: String,
        as_band: bool,
        order_key_0: SortValue,
        order_key_1: SortValue,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue },
    r#"
    SELECT entry.entry_sort_key AS order_key_0, entry.entry_artist AS order_key_1,
           entry.*, artist.*, image.*
    FROM @bae_records::records::artist_members::ArtistMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    JOIN @bae_records::records::browse_fragments::ArtistRecord AS artist
      ON artist.artist_id = entry.entry_artist
    LEFT JOIN @bae_records::records::files::ArtistImageVersion AS image
           ON image.id = entry.entry_artist
    WHERE (entry.entry_sort_key, entry.entry_artist) >= (:order_key_0, :order_key_1)
    ORDER BY entry.entry_sort_key, entry.entry_artist
    LIMIT :limit
"#
);

// [`PersonMemberWindow`] from the section's top.
coven::read!(
    writer PersonMemberTop(artist: String, as_band: bool, limit: i64)
        { order_key_0: SortValue, order_key_1: SortValue },
    r#"
    SELECT entry.entry_sort_key AS order_key_0, entry.entry_artist AS order_key_1,
           entry.*, artist.*, image.*
    FROM @bae_records::records::artist_members::ArtistMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    JOIN @bae_records::records::browse_fragments::ArtistRecord AS artist
      ON artist.artist_id = entry.entry_artist
    LEFT JOIN @bae_records::records::files::ArtistImageVersion AS image
           ON image.id = entry.entry_artist
    ORDER BY entry.entry_sort_key, entry.entry_artist
    LIMIT :limit
"#
);

// How many people a membership section lists.
coven::read!(
    writer PersonMemberCount(artist: String, as_band: bool) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_records::records::artist_members::ArtistMembershipEntry(artist: :artist, as_band: :as_band) AS entry
"#
);

// How many people of a membership section come before a key of its order.
coven::read!(
    writer PersonMembersBefore(
        artist: String,
        as_band: bool,
        order_key_0: SortValue,
        order_key_1: SortValue
    ) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_records::records::artist_members::ArtistMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    WHERE (entry.entry_sort_key, entry.entry_artist) < (:order_key_0, :order_key_1)
"#
);

// The key of the person at the place `index` of a membership section, or of
// its last when the section ends before it.
coven::read!(
    writer PersonMemberKeyAt(artist: String, as_band: bool, index: i64)
        { order_key_0: SortValue, order_key_1: SortValue },
    r#"
    SELECT entry.entry_sort_key AS order_key_0, entry.entry_artist AS order_key_1
    FROM @bae_records::records::artist_members::ArtistMembershipEntry(artist: :artist, as_band: :as_band) AS entry
    ORDER BY entry.entry_sort_key, entry.entry_artist
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*)
         FROM @bae_records::records::artist_members::ArtistMembershipEntry(artist: :artist, as_band: :as_band) AS counted) - 1)
"#
);

impl LibraryViews {
    /// Follow one window of the membership section `side` of `artist`'s page:
    /// the rows from a key of its order on.
    pub fn subscribe_person_member_window(
        &self,
        artist: &str,
        side: MembershipSide,
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<PersonMember>, bae_store::DbError>
    {
        let artist = artist.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |window| {
                person_member_window_read(&artist, side, window)
            })
            .process(|window, rows| {
                let rows = rows
                    .into_iter()
                    .map(|(row, key)| Ok((row.into_member()?, key)))
                    .collect::<Result<_, DbError>>()?;
                Ok(WindowRead { window: window.clone(), rows })
            })
    }

    /// Follow how many people the membership section `side` of `artist`'s page
    /// lists.
    pub fn subscribe_person_member_count(
        &self,
        artist: &str,
        side: MembershipSide,
    ) -> coven::LiveQuery<u64, bae_store::DbError> {
        self.store
            .subscribe_row(PersonMemberCountParams {
                artist: artist.to_string(),
                as_band: side.as_band(),
            })
            .process(|row| list_count(row.entries))
    }

    /// Follow how many people of the membership section come before the row at
    /// a key; the caller changes the key on the same query.
    pub fn subscribe_person_member_position(
        &self,
        artist: &str,
        side: MembershipSide,
        initial: OrderKey,
    ) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
        let artist = artist.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |key| {
                let [order_key_0, order_key_1] = member_key_values(key)?;
                Ok(PersonMembersBeforeParams {
                    artist: artist.clone(),
                    as_band: side.as_band(),
                    order_key_0,
                    order_key_1,
                })
            })
            .process(|_, rows| {
                list_count(exactly_one::<PersonMembersBeforeParams, _>(rows)?.entries)
            })
    }

    /// The key of the person at `position` of the membership section `side`,
    /// or of its last when it ends before it; `None` for an empty section.
    pub async fn person_member_key_at(
        &self,
        artist: &str,
        side: MembershipSide,
        position: u64,
    ) -> Result<Option<OrderKey>, DbError> {
        let statement = PersonMemberKeyAtParams {
            artist: artist.to_string(),
            as_band: side.as_band(),
            index: bae_store::list_windows::sql_bound(position),
        };
        self.store
            .read(move |sql| {
                Ok(statement_optional(&sql, &statement)?
                    .map(|row| OrderKey::new(vec![row.order_key_0, row.order_key_1])))
            })
            .await
    }
}

/// One delivery of a membership section's window as the page shows it.
pub fn resolve_person_member_window(read: WindowRead<PersonMember>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, crate::ListRows::PersonMembers)
}

/// The two values a membership section's order `key` holds.
fn member_key_values(key: &OrderKey) -> Result<[SortValue; 2], DbError> {
    <[SortValue; 2]>::try_from(key.values().to_vec())
        .map_err(|values| DbError::unreadable("a person page's membership key", values))
}

/// The read of the `window` of a membership section, each person with their
/// key.
fn person_member_window_read(
    artist: &str,
    side: MembershipSide,
    window: &ListWindow,
) -> Result<coven::ReadAs<(PersonMemberParts, OrderKey)>, DbError> {
    let (artist, as_band) = (artist.to_string(), side.as_band());
    let limit = bae_store::list_windows::sql_bound(window.limit);
    Ok(match &window.from {
        None => coven::ReadAs::new(PersonMemberTopParams { artist, as_band, limit }, |row| {
            (
                PersonMemberParts { entry: row.entry, artist: row.artist, image: row.image },
                OrderKey::new(vec![row.order_key_0, row.order_key_1]),
            )
        }),
        Some(from) => {
            let [order_key_0, order_key_1] = member_key_values(from)?;
            coven::ReadAs::new(
                PersonMemberWindowParams { artist, as_band, order_key_0, order_key_1, limit },
                |row| {
                    (
                        PersonMemberParts {
                            entry: row.entry,
                            artist: row.artist,
                            image: row.image,
                        },
                        OrderKey::new(vec![row.order_key_0, row.order_key_1]),
                    )
                },
            )
        }
    })
}

/// The parts a row of a membership section reads.
#[derive(Debug, Clone, PartialEq)]
struct PersonMemberParts {
    entry: ArtistMembershipEntry,
    artist: ArtistRecord,
    image: Option<ArtistImageVersion>,
}

impl PersonMemberParts {
    /// The row as the page shows it.
    fn into_member(self) -> Result<PersonMember, DbError> {
        let artist = self.artist.into_artist()?;
        let version = self.image.and_then(ArtistImageVersion::into_version);
        Ok(PersonMember {
            picture: bae_records::artist_image_ref(&artist.id, version),
            instruments: self.entry.into_instruments()?,
            artist,
        })
    }
}
