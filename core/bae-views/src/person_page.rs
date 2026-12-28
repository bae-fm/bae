//! A person's page's sections (§2.3): what each section lists, whatever the
//! person did: an artist or composer, or anyone credited on a role. The works
//! come from a composer page's rows (`composer_detail.sql`), the albums from
//! the albums an artist's credits list (`album_person_link`) and the role
//! sections from the credits of releases and tracks. The apps' interface reads
//! each section's rows.

use super::*;
use bae_types::credit_role::{CreditRole, CreditedAs};

/// One section of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonSectionKind {
    Albums,
    Works,
    /// The members of the band.
    Members,
    /// The bands the person is a member of.
    MemberOf,
    /// The albums the person holds this role on.
    Role(CreditRole),
}

// Each album of the library that the *Albums* or a role section of the page of
// each person of `keys` lists, one row for each way it is listed, in the
// columns of [`PersonSectionItem`]. Each part starts from `keys`, so SQLite
// reads only their rows.
coven::fragment!(
    PersonCreditedAlbum with keys(person_id TEXT) {
        item_holder: sql,
        item_kind: sql,
        item_role: sql,
        item_role_words: sql,
        item_rank: sql,
        item_id: sql
    },
    r#"
    SELECT link.person_id AS item_holder, 'albums' AS item_kind, NULL AS item_role,
           NULL AS item_role_words, 0 AS item_rank, link.album_id AS item_id
    FROM keys
    CROSS JOIN album_person_link AS link ON link.person_id = keys.person_id
    UNION ALL
    SELECT held.holder_id, 'role', held.held_role, held.held_role_words, 4 + held.held_rank,
           held.held_album
    FROM @bae_records::records::person_role_fragments::PersonRoleCredit(
             holders: (SELECT * FROM keys)) AS held
    CROSS JOIN album_listing AS listing ON listing.album_id = held.held_album
"#
);

// Each work that the *Works* section of the page of each person of `keys`
// lists, the parts beneath the works among them: `item_place` is 0 for a work
// and more for a part.
coven::fragment!(
    PersonCreditedWork with keys(person_id TEXT) {
        item_holder: sql,
        item_id: sql,
        item_place: sql
    },
    r#"
    SELECT listing.person_id AS item_holder, listing.item_id, listing.place AS item_place
    FROM keys
    CROSS JOIN composer_detail_row AS listing
            ON listing.person_id = keys.person_id AND listing.section = 0
"#
);

// Each album or work that a section of the page of each person of `keys` lists,
// one row for each: its holder, the section's kind ('albums', 'works',
// 'members', 'member_of' or 'role'), the role of a role section, where the
// section comes in the page's order (albums, works, members, member of, then
// each role, musicians before production before the rest) and the item. An
// album a person holds a role on through several credits is one item. Each part
// starts from `keys`, so SQLite reads only their rows.
coven::fragment!(
    PersonSectionItem with keys(person_id TEXT) {
        item_holder: sql,
        item_kind: sql,
        item_role: sql,
        item_role_words: sql,
        item_rank: sql,
        item_id: sql
    },
    r#"
    SELECT album.item_holder, album.item_kind, album.item_role, album.item_role_words,
           album.item_rank, album.item_id
    FROM @crate::person_page::PersonCreditedAlbum(keys: (SELECT * FROM keys)) AS album
    UNION ALL
    SELECT work.item_holder, 'works', NULL, NULL, 1, work.item_id
    FROM @crate::person_page::PersonCreditedWork(keys: (SELECT * FROM keys)) AS work
    WHERE work.item_place = 0
    UNION ALL
    SELECT edge.shown_band, 'members', NULL, NULL, 2, edge.shown_member
    FROM keys
    CROSS JOIN @bae_records::records::person_members::ShownMembership AS edge
            ON edge.shown_band = keys.person_id
    UNION ALL
    SELECT edge.shown_member, 'member_of', NULL, NULL, 3, edge.shown_band
    FROM keys
    CROSS JOIN @bae_records::records::person_members::ShownMembership AS edge
            ON edge.shown_member = keys.person_id
"#
);

// Each section of the page of each person of `keys`, one row for each: its holder, its kind
// ('albums', 'works', 'members', 'member_of' or 'role'), the role of a role
// section, how many albums, rows or people it lists and where it comes in the
// page's order (albums, works, members, member of, then each role, musicians
// before production before the rest). A section with nothing is no row.
coven::fragment!(
    PersonSectionRow complete with keys(person_id TEXT) {
        section_holder: sql,
        section_kind: String,
        section_role: Option<String>,
        section_role_words: Option<String>,
        section_entries: i64,
        section_rank: i64
    },
    r#"
    SELECT item.item_holder AS section_holder, item.item_kind AS section_kind,
           item.item_role AS section_role, item.item_role_words AS section_role_words,
           COUNT(DISTINCT item.item_id) AS section_entries, MIN(item.item_rank) AS section_rank
    FROM @crate::person_page::PersonSectionItem(keys: (SELECT * FROM keys)) AS item
    GROUP BY item.item_holder, item.item_kind, item.item_role, item.item_role_words
"#
);

/// One section of a person's page as a row's JSON lists it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct SectionEntry {
    pub kind: String,
    pub role: Option<String>,
    pub role_words: Option<String>,
    pub entries: i64,
}

/// The kind of section its columns name.
pub fn section_kind_from(
    kind: &str,
    role: Option<&str>,
    role_words: Option<&str>,
) -> Result<PersonSectionKind, DbError> {
    Ok(match (kind, role) {
        ("albums", None) => PersonSectionKind::Albums,
        ("works", None) => PersonSectionKind::Works,
        ("members", None) => PersonSectionKind::Members,
        ("member_of", None) => PersonSectionKind::MemberOf,
        ("role", Some(role)) => {
            let credited = CreditedAs::from_columns(role, role_words.map(str::to_owned), "[]")
                .map_err(|error| DbError::unreadable("a person page's role", error))?;
            PersonSectionKind::Role(credited.role)
        }
        _ => return Err(DbError::unreadable("a person page's section", kind.to_owned())),
    })
}
