//! What the catalogs list for a person beyond the library's, as the lists of a
//! page show it: each album and work once, over the records domain's rows of
//! each catalog's list, and the reads of one section's part of it.

use bae_store::list_windows::SortValue;

// Each work that the catalogs list for a person of `keys` and that no row of
// the *Works* list shows: one the library lacks, or one it holds that no credit
// lists on the person's page (`catalog_work`). A part of a work the catalogs
// list and the library lacks is no item, as the section counts works and not
// their parts. The works come from one list, so nothing groups them. The person
// and the work are one string in the `NOT IN`, which SQLite answers from an
// index: it reads the whole set for each row whose pair of values it misses.
coven::fragment!(
    CatalogWork complete with keys(person_id TEXT) {
        catalog_holder: sql,
        catalog_id: sql,
        catalog_title: sql,
        catalog_title_sort_key: sql,
        catalog_year: sql,
        catalog_credit: sql,
        catalog_work: sql
    },
    r#"
    SELECT work.entry_holder AS catalog_holder, work.identity AS catalog_id,
           work.entry_title AS catalog_title, title.title_sort_key AS catalog_title_sort_key,
           work.entry_year AS catalog_year, work.entry_credit AS catalog_credit,
           work.entry_held_work AS catalog_work
    FROM @bae_records::records::artist_list_fragments::PersonListedWork(
             keys: (SELECT * FROM keys)) AS work
    CROSS JOIN @bae_views::artist_list_titles::ArtistListTitle AS title
            ON title.title_list = work.entry_list AND title.title_artist = work.entry_artist
               AND title.title_item = work.identity
    WHERE NOT work.parent_lacked
      AND work.entry_holder || '/' || work.identity NOT IN (
          SELECT credited.item_holder || '/' || held.held_key
          FROM @bae_views::person_page::PersonCreditedWork(keys: (SELECT * FROM keys)) AS credited
          CROSS JOIN @bae_records::records::artist_list_fragments::LibraryWorkByCatalogId AS held
                  ON held.held_work = credited.item_id)
"#
);

// Each row of the catalogs' album lists of a person of `keys` that the list of
// its section shows beyond the library's: an album the library lacks, or one it
// holds that no credit lists in the section. `entry_item` is the same for two
// catalogs' rows of one album.
coven::fragment!(
    CatalogAlbumEntry complete with keys(person_id TEXT) {
        entry_holder: sql,
        entry_section: sql,
        entry_role: sql,
        entry_role_words: sql,
        entry_rank: sql,
        entry_item: sql,
        entry_album: sql,
        entry_catalog: sql,
        entry_list: sql,
        entry_artist: sql,
        entry_listed_item: sql,
        identity: sql,
        entry_title: sql,
        entry_year: sql,
        entry_credit: sql,
        entry_cover: sql
    },
    r#"
    SELECT listed.entry_holder, listed.entry_section, listed.entry_role,
           listed.entry_role_words, listed.entry_rank,
           COALESCE(listed.entry_held_album, listed.identity) AS entry_item,
           listed.entry_held_album AS entry_album, listed.entry_catalog, listed.entry_list,
           listed.entry_artist, listed.entry_item AS entry_listed_item, listed.identity,
           listed.entry_title, listed.entry_year, listed.entry_credit, listed.entry_cover
    FROM @bae_records::records::artist_list_fragments::PersonListedAlbum(
             keys: (SELECT * FROM keys)) AS listed
    WHERE listed.entry_held_album IS NULL
       OR NOT EXISTS (
           SELECT 1
           FROM @bae_views::person_page::PersonCreditedAlbum(keys: (SELECT * FROM keys))
                AS credited
           WHERE credited.item_id = listed.entry_held_album
             AND credited.item_holder = listed.entry_holder
             AND credited.item_kind = listed.entry_section
             AND COALESCE(credited.item_role, '') = listed.entry_role
             AND COALESCE(credited.item_role_words, '') = listed.entry_role_words)
"#
);

// The albums of [`CatalogAlbumEntry`], one row for each and section, with the
// album the library holds of it (`catalog_album`). Two catalogs' rows of one
// album are one, with MusicBrainz's words where it has any: `preferred` is the
// one MIN of the query, so SQLite takes the other columns from a row that
// reaches it.
coven::fragment!(
    CatalogAlbum complete with keys(person_id TEXT) {
        catalog_holder: sql,
        catalog_kind: sql,
        catalog_role: sql,
        catalog_role_words: sql,
        catalog_id: sql,
        catalog_title: sql,
        catalog_title_sort_key: sql,
        catalog_year: sql,
        catalog_credit: sql,
        catalog_cover: sql,
        catalog_album: sql,
        preferred: sql
    },
    r#"
    SELECT listed.entry_holder AS catalog_holder, listed.entry_section AS catalog_kind,
           NULLIF(listed.entry_role, '') AS catalog_role,
           NULLIF(listed.entry_role_words, '') AS catalog_role_words,
           listed.identity AS catalog_id, listed.entry_title AS catalog_title,
           title.title_sort_key AS catalog_title_sort_key,
           listed.entry_year AS catalog_year, listed.entry_credit AS catalog_credit,
           listed.entry_cover AS catalog_cover, listed.entry_album AS catalog_album,
           MIN(listed.entry_catalog = 'discogs') AS preferred
    FROM @crate::reads::person_listing::catalog::CatalogAlbumEntry(
             keys: (SELECT * FROM keys)) AS listed
    CROSS JOIN @bae_views::artist_list_titles::ArtistListTitle AS title
            ON title.title_list = listed.entry_list AND title.title_artist = listed.entry_artist
               AND title.title_item = listed.entry_listed_item
    GROUP BY listed.entry_holder, listed.entry_section, listed.entry_role,
             listed.entry_role_words, listed.entry_item
"#
);

// [`CatalogWork`] and [`CatalogAlbum`] in one shape. `catalog_id` is the
// MusicBrainz id of the release group or work, or Discogs' `master:123` or
// `release:456` where no release group is known.
coven::fragment!(
    CatalogItem complete with keys(person_id TEXT) {
        catalog_holder: sql,
        catalog_kind: sql,
        catalog_role: sql,
        catalog_role_words: sql,
        catalog_id: sql,
        catalog_title: sql,
        catalog_title_sort_key: sql,
        catalog_year: sql,
        catalog_credit: sql,
        catalog_cover: sql,
        catalog_work: sql,
        catalog_album: sql
    },
    r#"
    SELECT work.catalog_holder, 'works' AS catalog_kind, NULL AS catalog_role,
           NULL AS catalog_role_words, work.catalog_id, work.catalog_title,
           work.catalog_title_sort_key, work.catalog_year, work.catalog_credit,
           NULL AS catalog_cover, work.catalog_work, NULL AS catalog_album
    FROM @crate::reads::person_listing::catalog::CatalogWork(keys: (SELECT * FROM keys)) AS work
    UNION ALL
    SELECT album.catalog_holder, album.catalog_kind, album.catalog_role,
           album.catalog_role_words, album.catalog_id, album.catalog_title,
           album.catalog_title_sort_key, album.catalog_year, album.catalog_credit,
           album.catalog_cover, NULL, album.catalog_album
    FROM @crate::reads::person_listing::catalog::CatalogAlbum(keys: (SELECT * FROM keys)) AS album
"#
);

// The catalog part of a section's list of the artist `artist` shows as: the
// items of its kind and role, each with its key. The items the library holds
// come first, then the rest by year, one of unknown year last, then title and
// id.
coven::fragment!(
    CatalogPart complete(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>
    ) {
        catalog_id: sql,
        catalog_title: sql,
        catalog_year: sql,
        catalog_credit: sql,
        catalog_cover: sql,
        catalog_work: sql,
        catalog_album: sql,
        order_key_0: sql,
        order_key_1: sql,
        order_key_2: sql,
        order_key_3: sql
    },
    r#"
    SELECT item.catalog_id, item.catalog_title, item.catalog_year, item.catalog_credit,
           item.catalog_cover, item.catalog_work, item.catalog_album,
           item.catalog_work IS NULL AND item.catalog_album IS NULL AS order_key_0,
           COALESCE(item.catalog_year, 4294967296) AS order_key_1,
           item.catalog_title_sort_key AS order_key_2,
           item.catalog_id AS order_key_3
    FROM @crate::reads::person_listing::catalog::CatalogItem(keys: (
             SELECT shown.shown_person_id AS person_id
             FROM @bae_records::records::browse_fragments::ShownPerson AS shown
             WHERE shown.person_id = :artist)) AS item
    WHERE item.catalog_kind = :kind
      AND item.catalog_role IS :role
      AND item.catalog_role_words IS :role_words
"#
);

// The rows of a catalog part from its start, at most `limit`, each with what
// the library holds of it.
coven::read!(
    CatalogPartTop(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        limit: i64
    ) {
        catalog_id: String,
        catalog_title: String,
        catalog_year: Option<u32>,
        catalog_credit: Option<String>,
        catalog_cover: Option<String>,
        catalog_work: Option<String>,
        catalog_album: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue,
    },
    r#"
    SELECT part.catalog_id, part.catalog_title, part.catalog_year, part.catalog_credit,
           part.catalog_cover, part.catalog_work, part.catalog_album, part.order_key_0,
           part.order_key_1, part.order_key_2, part.order_key_3, work.*, card.*
    FROM (SELECT listed.*
          FROM @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words) AS listed
          ORDER BY listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
          LIMIT :limit) AS part
    LEFT JOIN @bae_bridge_shared::reads::work_rows::ListedWork AS work
           ON work.work_id = part.catalog_work
    LEFT JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS card
           ON card.summary_album_id = part.catalog_album
    ORDER BY part.order_key_0, part.order_key_1, part.order_key_2, part.order_key_3
    LIMIT :limit
"#
);

// [`CatalogPartTop`] from a key of the part's order.
coven::read!(
    CatalogPartWindow(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue,
        limit: i64
    ) {
        catalog_id: String,
        catalog_title: String,
        catalog_year: Option<u32>,
        catalog_credit: Option<String>,
        catalog_cover: Option<String>,
        catalog_work: Option<String>,
        catalog_album: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue,
    },
    r#"
    SELECT part.catalog_id, part.catalog_title, part.catalog_year, part.catalog_credit,
           part.catalog_cover, part.catalog_work, part.catalog_album, part.order_key_0,
           part.order_key_1, part.order_key_2, part.order_key_3, work.*, card.*
    FROM (SELECT listed.*
          FROM @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words) AS listed
          WHERE (listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3)
                >= (:order_key_0, :order_key_1, :order_key_2, :order_key_3)
          ORDER BY listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3
          LIMIT :limit) AS part
    LEFT JOIN @bae_bridge_shared::reads::work_rows::ListedWork AS work
           ON work.work_id = part.catalog_work
    LEFT JOIN @bae_bridge_shared::reads::album_card::AlbumGridCard AS card
           ON card.summary_album_id = part.catalog_album
    ORDER BY part.order_key_0, part.order_key_1, part.order_key_2, part.order_key_3
    LIMIT :limit
"#
);

// How many items of a catalog part come before a key of its order.
coven::read!(
    CatalogPartBefore(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue
    ) { entries: u64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @crate::reads::person_listing::catalog::CatalogPart(
             artist: :artist, kind: :kind, role: :role, role_words: :role_words) AS listed
    WHERE (listed.order_key_0, listed.order_key_1, listed.order_key_2, listed.order_key_3)
          < (:order_key_0, :order_key_1, :order_key_2, :order_key_3)
"#
);
