//! The key of the row at a position of a person page's section list: of the
//! library's part, else of the catalog part that follows it.

use super::{catalog_columns, list_key, CATALOG, HELD};
use crate::reads::composer_page::PageParts;
use bae_store::list_windows::{sql_bound, OrderKey, SortValue};
use bae_store::query::to_u64;
use bae_store::{statement_optional, DbError, ReadContext, Store};
use bae_views::person_page::PersonSectionKind;

// The key of the item of a catalog part that is at the place `position` of a
// section of albums, whose library albums come before the part; no row when
// a library album is there or the list ends before it.
coven::read!(
    CatalogPartKeyAfterAlbums(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        position: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue },
    r#"
    WITH held AS MATERIALIZED (
        SELECT counted.entries
        FROM @crate::reads::person_albums::SectionAlbumCount(
                 artist: :artist, role: :role, role_words: :role_words) AS counted
    )
    SELECT listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
    FROM held
    CROSS JOIN @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words) AS listed
    WHERE :position >= held.entries
    ORDER BY listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
    LIMIT 1 OFFSET :position - (SELECT before.entries FROM held AS before)
"#
);

// The key of the part's last item, for a `position` past the library's
// albums.
coven::read!(
    CatalogPartLastKeyAfterAlbums(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        position: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue },
    r#"
    WITH held AS MATERIALIZED (
        SELECT counted.entries
        FROM @crate::reads::person_albums::SectionAlbumCount(
                 artist: :artist, role: :role, role_words: :role_words) AS counted
    )
    SELECT listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
    FROM held
    CROSS JOIN @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words) AS listed
    WHERE :position >= held.entries
    ORDER BY listed.order_key_0 DESC, listed.order_key_1 DESC, listed.order_key_2 DESC,
             listed.order_key_3 DESC
    LIMIT 1
"#
);

// [`CatalogPartKeyAfterAlbums`] for the *Works* section, whose library rows are
// the works of the composer's page.
coven::read!(
    CatalogPartKeyAfterWorks(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        max_section: i64,
        position: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue },
    r#"
    WITH held AS MATERIALIZED (
        SELECT length.entries
        FROM @crate::reads::composer_page::ComposerListingLength(
                 artist: :artist, max_section: :max_section) AS length
    )
    SELECT listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
    FROM held
    CROSS JOIN @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words) AS listed
    WHERE :position >= held.entries
    ORDER BY listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
    LIMIT 1 OFFSET :position - (SELECT before.entries FROM held AS before)
"#
);

// [`CatalogPartLastKeyAfterAlbums`] for the *Works* section.
coven::read!(
    CatalogPartLastKeyAfterWorks(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        max_section: i64,
        position: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue },
    r#"
    WITH held AS MATERIALIZED (
        SELECT length.entries
        FROM @crate::reads::composer_page::ComposerListingLength(
                 artist: :artist, max_section: :max_section) AS length
    )
    SELECT listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
    FROM held
    CROSS JOIN @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words) AS listed
    WHERE :position >= held.entries
    ORDER BY listed.order_key_0 DESC, listed.order_key_1 DESC, listed.order_key_2 DESC,
             listed.order_key_3 DESC
    LIMIT 1
"#
);

/// The key of the row at `position` of the list of `section`, or of its last
/// when it ends before it; `None` for an empty list.
pub(crate) async fn person_listing_key_at(
    store: &Store,
    artist: &str,
    section: PersonSectionKind,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let artist = artist.to_string();
    store.read(move |sql| key_at_on(&sql, &artist, &section, position)).await
}

/// [`person_listing_key_at`] on a read's snapshot. The count of the library's
/// rows says which part the position is in.
fn key_at_on(
    sql: &ReadContext<'_>,
    artist: &str,
    section: &PersonSectionKind,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let is_works = *section == PersonSectionKind::Works;
    let held = if is_works {
        crate::reads::composer_page::works_rows_on(sql, artist)?
    } else {
        crate::reads::person_albums::person_album_count_on(sql, artist, section)?
    };
    if position >= to_u64(held, "a count")? {
        if let Some(key) = catalog_key_at_on(sql, artist, section, position)? {
            return Ok(Some(list_key(CATALOG, key)));
        }
    }
    let key = if is_works {
        crate::reads::composer_page::key_at_on(sql, artist, PageParts::WorksOnly, position)?
    } else {
        crate::reads::person_albums::person_album_key_at_on(sql, artist, section, position)?
    };
    Ok(key.map(|key| list_key(HELD, key)))
}

/// The key of the catalog item at `position` of the list of `section`, past the
/// library's rows, or of its last when the list ends before `position`; `None`
/// when the catalogs list nothing for the section.
fn catalog_key_at_on(
    sql: &ReadContext<'_>,
    artist: &str,
    section: &PersonSectionKind,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let (kind, role, role_words) = catalog_columns(section);
    let position = sql_bound(position);
    macro_rules! key_of {
        ($statement:expr) => {
            statement_optional(sql, &$statement)?.map(|row| {
                let values = [row.order_key_0, row.order_key_1, row.order_key_2, row.order_key_3];
                OrderKey::new(values.to_vec())
            })
        };
    }
    let artist = artist.to_string();
    Ok(if *section == PersonSectionKind::Works {
        let max_section = PageParts::WorksOnly.max_section();
        let (other_artist, other_kind) = (artist.clone(), kind.clone());
        let (other_role, other_words) = (role.clone(), role_words.clone());
        let key = key_of!(CatalogPartKeyAfterWorksParams {
            artist,
            kind,
            role,
            role_words,
            max_section,
            position,
        });
        match key {
            Some(key) => Some(key),
            None => key_of!(CatalogPartLastKeyAfterWorksParams {
                artist: other_artist,
                kind: other_kind,
                role: other_role,
                role_words: other_words,
                max_section,
                position,
            }),
        }
    } else {
        let (other_artist, other_kind) = (artist.clone(), kind.clone());
        let (other_role, other_words) = (role.clone(), role_words.clone());
        let key =
            key_of!(CatalogPartKeyAfterAlbumsParams { artist, kind, role, role_words, position });
        match key {
            Some(key) => Some(key),
            None => key_of!(CatalogPartLastKeyAfterAlbumsParams {
                artist: other_artist,
                kind: other_kind,
                role: other_role,
                role_words: other_words,
                position,
            }),
        }
    })
}
