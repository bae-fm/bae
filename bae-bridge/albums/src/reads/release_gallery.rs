//! A release's gallery: every picture it can show, grouped by where each
//! comes from, read through one live subscription whose release changes in
//! place. The groups are the release's image files, the pictures embedded in
//! its audio, and one for each catalog that offered pictures, in that order,
//! with the saved cover first when none of them is it. Every platform's
//! gallery draws it.

use crate::types::{
    BridgePictureName, BridgeReleaseGallery, BridgeReleaseGalleryRequest,
    BridgeReleaseGallerySnapshot, BridgeReleasePicture, BridgeReleasePictureGroup,
    BridgeReleaseShown,
};
#[cfg(desktop)]
use bae_bridge_shared::{
    BridgeCatalog, BridgeCoverLabel, BridgeRemoteCoverSelection, BridgeRemoteImageSet,
};
use bae_bridge_shared::{
    BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverImageType, BridgeCoverKey,
    BridgeCoverSelection, BridgeGalleryGroupKind, BridgeGalleryNeighbours, BridgeGallerySource,
};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::CoverImageType;
#[cfg(desktop)]
use bae_catalogs::remote_image::RemoteCover;
use bae_store::{DbError, Store};
use bae_types::gallery_shown::GalleryShown;

// The gallery of the release `:release` in one row, or no row for a release
// the library does not hold. Each column is what a screen draws, and the
// statement counts and groups every one:
//
// - `cover`: the saved cover, as an entry of its own, only when the cover is
//   made from no image file, no embedded picture of the release and no
//   catalog image the last fetch stored (one made from any of them is that
//   entry), and not while no fetch stored a list and the cover is a catalog's
//   image (it is then the first entry of that catalog's group).
// - `files` and `embedded`: the release's image files in natural name order
//   and its embedded pictures in their order, and none when it has none,
//   with `file_count` and `embedded_count`.
// - `catalogs`: each catalog that has pictures to draw, with its `count` and
//   its pictures in the order offered, those offered first first. While no
//   fetch stored a list, each such catalog is `listed: false`: the cover's
//   own catalog, with the cover as its only picture when it is that
//   catalog's image.
// - `pending`: each catalog the release's records name that this device
//   waits for and has no picture of.
// - `waiting`: whether this device waits for any catalog's list.
// - `total`: how many pictures the gallery has.
// - `catalog_linked`: whether a catalog links the release.
// - `cover_from_discogs`: whether the saved cover is a Discogs image.
// - `records` and `values_page`: the release's catalog records and the page
//   its values came from, which name the page that has its Discogs pictures.
//
// A device that does not download catalog pictures (`:catalogs` false) has no
// catalog entry, no catalog group and no awaited list.
//
// Each entry names whether it is the release's saved cover.
coven::read!(
    ReleaseGalleryRead(release: String, catalogs: bool) {
        cover: Option<String>,
        files: Option<String>,
        file_count: i64,
        embedded: Option<String>,
        embedded_count: i64,
        catalogs: String,
        pending: String,
        waiting: bool,
        total: i64,
        catalog_linked: bool,
        cover_from_discogs: bool,
        records: String,
        values_page: Option<String>,
    },
    r#"
    WITH
    made AS MATERIALIZED (
        SELECT cover.version, cover.source_file, cover.embedded_picture,
               cover.original_catalog, cover.original_url
        FROM @bae_records::records::files::CoverVersion AS cover
        WHERE cover.id = :release AND cover.version IS NOT NULL),
    stored AS MATERIALIZED (
        SELECT fetched.linked
        FROM @bae_records::release_cover_lists::ReleaseCoverFetch AS fetched
        WHERE fetched.release_id = :release),
    offers AS MATERIALIZED (
        SELECT entry.position, entry.source, entry.cover,
               EXISTS (SELECT 1 FROM made
                       WHERE made.original_catalog = entry.source
                         AND made.original_url = json_extract(entry.cover, '$.image.url'))
                   AS is_cover
        FROM @bae_records::release_cover_lists::ReleaseCoverEntry AS entry
        WHERE entry.release_id = :release AND :catalogs),
    -- The saved cover is the first entry of its own catalog's group while no
    -- fetch stored a list.
    grouped_cover AS (
        SELECT made.original_catalog AS catalog, made.version
        FROM made
        WHERE made.source_file IS NULL AND made.embedded_picture IS NULL
          AND made.original_catalog IS NOT NULL
          AND :catalogs
          AND NOT EXISTS (SELECT 1 FROM stored)),
    pictures(catalog, pos, item) AS (
        SELECT offers.source, offers.position,
               json_object('kind', 'catalog', 'cover', json(offers.cover),
                           'is_cover', json(CASE WHEN offers.is_cover THEN 'true' ELSE 'false' END))
        FROM offers
        UNION ALL
        SELECT grouped_cover.catalog, -1,
               json_object('kind', 'saved', 'version', grouped_cover.version)
        FROM grouped_cover),
    groups(catalog, listed, first) AS (
        SELECT offers.source, 1, MIN(offers.position) FROM offers GROUP BY offers.source
        UNION ALL
        SELECT json_extract(record.value, '$.catalog'), 0, record.key
        FROM @bae_records::records::fragments::ReleaseRecords AS records,
             json_each(records.records) AS record
        WHERE records.records_release_id = :release AND :catalogs
          AND NOT EXISTS (SELECT 1 FROM stored)
          AND json_extract(record.value, '$.catalog') IN (
              SELECT listable.catalog
              FROM @bae_records::release_cover_lists::CoverListCatalogs AS listable)
        UNION ALL
        SELECT grouped_cover.catalog, 0, 1000000 FROM grouped_cover),
    catalog_groups AS (
        SELECT shown.catalog, shown.listed, shown.first,
               (SELECT COUNT(*) FROM pictures AS picture
                WHERE picture.catalog = shown.catalog) AS n
        FROM (SELECT grouping.catalog, MAX(grouping.listed) AS listed,
                     MIN(grouping.first) AS first
              FROM groups AS grouping GROUP BY grouping.catalog) AS shown),
    cover_item AS (
        SELECT json_object('kind', 'saved', 'version', made.version) AS item
        FROM made
        WHERE made.source_file IS NULL AND made.embedded_picture IS NULL
          AND NOT EXISTS (SELECT 1 FROM offers WHERE offers.is_cover)
          AND NOT EXISTS (SELECT 1 FROM grouped_cover)),
    file_items AS (
        SELECT ROW_NUMBER() OVER (
                   ORDER BY file.original_filename COLLATE natural_order, file.file_id) AS n,
               json_object('kind', 'file', 'file_id', file.file_id,
                           'name', file.original_filename,
                           'is_cover', json(CASE WHEN file.file_id IS
                               (SELECT made.source_file FROM made)
                               THEN 'true' ELSE 'false' END)) AS item
        FROM @bae_records::records::spread_fragments::ReleaseFileRow AS file
        WHERE file.release_id = :release
          AND file.content_type IN (
              SELECT showable.content_type
              FROM @bae_records::records::file_fragments::ShowableImageTypes AS showable)),
    embedded_items AS (
        SELECT picture.picture_position AS n,
               json_object('kind', 'embedded', 'picture_id', picture.picture_id,
                           'hash', picture.picture_hash,
                           'picture_type', picture.picture_type,
                           'file_count', picture.picture_file_count,
                           'is_cover', json(CASE WHEN picture.picture_id IS
                               (SELECT made.embedded_picture FROM made)
                               THEN 'true' ELSE 'false' END)) AS item
        FROM @bae_records::records::files::EmbeddedPictureEntry AS picture
        WHERE picture.picture_release = :release)
    SELECT
        (SELECT cover_item.item FROM cover_item) AS cover,
        (SELECT NULLIF(json_group_array(json(file_items.item) ORDER BY file_items.n), '[]')
         FROM file_items) AS files,
        (SELECT COUNT(*) FROM file_items) AS file_count,
        (SELECT NULLIF(json_group_array(json(embedded_items.item) ORDER BY embedded_items.n), '[]')
         FROM embedded_items) AS embedded,
        (SELECT COUNT(*) FROM embedded_items) AS embedded_count,
        (SELECT json_group_array(json_object(
                    'catalog', catalog_groups.catalog,
                    'listed', json(CASE WHEN catalog_groups.listed THEN 'true' ELSE 'false' END),
                    'count', catalog_groups.n,
                    'pictures', json((SELECT json_group_array(json(picture.item) ORDER BY picture.pos)
                                      FROM pictures AS picture
                                      WHERE picture.catalog = catalog_groups.catalog)))
                    ORDER BY catalog_groups.first)
         FROM catalog_groups WHERE catalog_groups.n > 0) AS catalogs,
        (SELECT json_group_array(catalog_groups.catalog ORDER BY catalog_groups.first)
         FROM catalog_groups WHERE catalog_groups.n = 0) AS pending,
        EXISTS (SELECT 1 FROM catalog_groups WHERE NOT catalog_groups.listed) AS waiting,
        (SELECT COUNT(*) FROM cover_item) + (SELECT COUNT(*) FROM file_items)
            + (SELECT COUNT(*) FROM embedded_items) + (SELECT COUNT(*) FROM pictures) AS total,
        COALESCE((SELECT stored.linked FROM stored),
                 EXISTS (SELECT 1 FROM groups WHERE NOT groups.listed)) AS catalog_linked,
        EXISTS (SELECT 1 FROM made WHERE made.original_catalog = 'discogs') AS cover_from_discogs,
        described.records AS records,
        columns.discogs_page AS values_page
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    JOIN @bae_records::records::fragments::ReleaseRecords AS described
      ON described.records_release_id = held.release_id
    JOIN @bae_records::records::read::ReleaseColumns AS columns
      ON columns.columns_release_id = held.release_id
    WHERE held.release_id = :release
"#
);

/// One picture of the statement's JSON columns.
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum PictureJson {
    /// The release's saved cover, listed apart from the sources' pictures.
    Saved {
        version: String,
    },
    File {
        file_id: String,
        name: String,
        is_cover: bool,
    },
    Embedded {
        picture_id: String,
        hash: String,
        picture_type: String,
        file_count: u32,
        is_cover: bool,
    },
    /// A phone downloads no catalog picture, so its statement returns none,
    /// and one that arrives does not parse.
    #[cfg(desktop)]
    Catalog {
        cover: RemoteCover,
        is_cover: bool,
    },
}

/// One catalog of the statement's `catalogs`.
#[cfg(desktop)]
#[derive(serde::Deserialize)]
struct CatalogJson {
    catalog: String,
    listed: bool,
    count: u32,
    pictures: Vec<PictureJson>,
}

impl PictureJson {
    /// The picture as the gallery of the release `release_id` shows it.
    fn picture(self, release_id: &str) -> Result<BridgeReleasePicture, DbError> {
        let release_image = |source| BridgeCoverImageSource::ReleaseImage {
            release_id: release_id.to_string(),
            source: BridgeGallerySource::from_core(source),
        };
        let (key, image, name, choice) = match self {
            Self::Saved { version } => (
                BridgeCoverKey::Saved,
                release_image(bae_records::GallerySource::Cover(bae_records::cover_ref_at(
                    release_id, version,
                ))),
                BridgePictureName::Cover,
                BridgeCoverChoice::Cover,
            ),
            Self::File { file_id, name, is_cover } => (
                BridgeCoverKey::File { file_id: file_id.clone() },
                release_image(bae_records::GallerySource::ReleaseFile { file_id: file_id.clone() }),
                BridgePictureName::File { name },
                BridgeCoverChoice::of(is_cover, BridgeCoverSelection::ReleaseImage { file_id }),
            ),
            Self::Embedded { picture_id, hash, picture_type, file_count, is_cover } => {
                let picture_type = CoverImageType::from_key(&picture_type).ok_or_else(|| {
                    DbError::unreadable("an embedded picture's type", picture_type)
                })?;
                (
                    BridgeCoverKey::Embedded { hash: hash.clone() },
                    release_image(bae_records::GallerySource::EmbeddedPicture { picture_id }),
                    BridgePictureName::Embedded {
                        picture_type: BridgeCoverImageType::from_core(picture_type),
                        file_count,
                    },
                    BridgeCoverChoice::of(is_cover, BridgeCoverSelection::EmbeddedCover { hash }),
                )
            }
            #[cfg(desktop)]
            Self::Catalog { cover, is_cover } => (
                BridgeCoverKey::Remote { url: cover.image.url.clone() },
                BridgeCoverImageSource::Remote {
                    image: BridgeRemoteImageSet::from_core(cover.image.clone()),
                },
                BridgePictureName::Catalog { label: BridgeCoverLabel::from_core(cover.label) },
                BridgeCoverChoice::of(
                    is_cover,
                    BridgeCoverSelection::RemoteCover {
                        selection: BridgeRemoteCoverSelection {
                            image: BridgeRemoteImageSet::from_core(cover.image),
                            source: BridgeCatalog::from_core(cover.source.catalog()),
                        },
                    },
                ),
            ),
        };
        Ok(BridgeReleasePicture { key, image, name, choice })
    }
}

/// The pictures of `pictures`, as the gallery of the release `release_id`
/// shows them.
fn pictures(
    pictures: Vec<PictureJson>,
    release_id: &str,
) -> Result<Vec<BridgeReleasePicture>, DbError> {
    pictures.into_iter().map(|picture| picture.picture(release_id)).collect()
}

/// The JSON column `json` of the statement, which `what` names.
fn parsed<T: serde::de::DeserializeOwned>(what: &str, json: &str) -> Result<T, DbError> {
    serde_json::from_str(json).map_err(|error| DbError::unreadable_json(what, json, error))
}

/// The catalog the stored `catalog` value names.
#[cfg(desktop)]
fn catalog_named(catalog: &str) -> Result<Catalog, DbError> {
    catalog.parse().map_err(|reason| DbError::unreadable("a gallery's catalog", reason))
}

/// The page on Discogs that has a release's Discogs pictures: the page of the
/// Discogs record in `records`, else `values_page`, which the release's values
/// came from, else none.
fn discogs_pictures_page(
    records: &str,
    values_page: Option<&str>,
) -> Result<Option<url::Url>, DbError> {
    let records = bae_records::records::read::records_of_json(records)?;
    match records.iter().find(|record| record.catalog() == Catalog::Discogs) {
        Some(record) => Ok(Some(record.page())),
        None => bae_store::url_column::decode("releases.discogs_page", values_page),
    }
}

/// The key of the picture of `groups` that is the release's saved cover.
fn cover_key(groups: &[BridgeReleasePictureGroup]) -> Option<BridgeCoverKey> {
    groups
        .iter()
        .flat_map(|group| &group.pictures)
        .find(|picture| picture.choice == BridgeCoverChoice::Cover)
        .map(|picture| picture.key.clone())
}

impl BridgeReleaseShown {
    /// What a release's gallery of `groups`, which has `total` pictures,
    /// shows: the picture `focus` names while the gallery has it, otherwise
    /// the release's cover, otherwise the first.
    pub fn of(
        groups: &[BridgeReleasePictureGroup],
        total: u32,
        focus: Option<&BridgeCoverKey>,
    ) -> Option<Self> {
        // What the shown picture takes from its group.
        let heads: Vec<(BridgeGalleryGroupKind, Option<url::Url>)> =
            groups.iter().map(|group| (group.kind.clone(), group.discogs_page.clone())).collect();
        let listed: Vec<(&(BridgeGalleryGroupKind, Option<url::Url>), &BridgeReleasePicture)> =
            groups
                .iter()
                .zip(&heads)
                .flat_map(|(group, head)| group.pictures.iter().map(move |picture| (head, picture)))
                .collect();
        let cover = cover_key(groups);
        GalleryShown::of(&listed, total, |picture| picture.key.clone(), focus, cover.as_ref()).map(
            |shown| Self {
                picture: shown.picture,
                group: shown.group.0,
                position: shown.position,
                total: shown.total,
                neighbours: shown
                    .neighbours
                    .map(|around| BridgeGalleryNeighbours::from_core(around, |key| key)),
                discogs_page: shown.group.1,
            },
        )
    }
}

/// What `gallery` shows for a request that focuses `focus`, which an app's
/// fake of core answers the request with.
#[cfg(feature = "test-hooks")]
#[uniffi::export]
pub fn bridge_fake_release_gallery_shown(
    gallery: BridgeReleaseGallery,
    focus: Option<BridgeCoverKey>,
) -> Option<BridgeReleaseShown> {
    let total = gallery.groups.iter().map(|group| group.count).sum();
    BridgeReleaseShown::of(&gallery.groups, total, focus.as_ref())
}

/// The gallery the statement's row says, for the release `release_id`, shown
/// on the picture `focus` names while the gallery has it.
fn gallery_of(
    release_id: &str,
    row: ReleaseGalleryReadRow,
    focus: Option<&BridgeCoverKey>,
    #[cfg(not(desktop))] bugs: &dyn coven::task::BugSink,
) -> Result<BridgeReleaseGallery, DbError> {
    let discogs_page = discogs_pictures_page(&row.records, row.values_page.as_deref())?;
    let mut groups = Vec::<BridgeReleasePictureGroup>::new();
    if let Some(json) = row.cover {
        let cover = parsed::<PictureJson>("a gallery's saved cover", &json)?;
        groups.push(BridgeReleasePictureGroup {
            kind: BridgeGalleryGroupKind::Cover,
            count: 1,
            #[cfg(desktop)]
            waiting: false,
            discogs_page: discogs_page.clone().filter(|_| row.cover_from_discogs),
            pictures: vec![cover.picture(release_id)?],
        });
    }
    for (kind, json, counted) in [
        (
            BridgeGalleryGroupKind::ReleaseFiles,
            row.files,
            ("a gallery's file count", row.file_count),
        ),
        (
            BridgeGalleryGroupKind::Embedded,
            row.embedded,
            ("a gallery's embedded count", row.embedded_count),
        ),
    ] {
        if let Some(json) = json {
            groups.push(BridgeReleasePictureGroup {
                kind,
                count: bae_store::query::to_u32(counted.1, counted.0)?,
                #[cfg(desktop)]
                waiting: false,
                discogs_page: None,
                pictures: pictures(parsed("a gallery's pictures", &json)?, release_id)?,
            });
        }
    }
    #[cfg(desktop)]
    for group in parsed::<Vec<CatalogJson>>("a gallery's catalogs", &row.catalogs)? {
        let catalog = catalog_named(&group.catalog)?;
        groups.push(BridgeReleasePictureGroup {
            kind: BridgeGalleryGroupKind::Catalog {
                source_name: catalog.cover_source_name().to_string(),
            },
            count: group.count,
            waiting: !group.listed,
            discogs_page: discogs_page.clone().filter(|_| catalog == Catalog::Discogs),
            pictures: pictures(group.pictures, release_id)?,
        });
    }
    // A phone downloads no catalog picture, so its statement returns no
    // catalog group.
    #[cfg(not(desktop))]
    if row.catalogs != "[]" {
        return Err(DbError::reported_invariant(
            bugs,
            "read a release's gallery",
            "a phone's gallery has a catalog group",
        ));
    }
    #[cfg(desktop)]
    let pending = parsed::<Vec<String>>("a gallery's pending catalogs", &row.pending)?
        .iter()
        .map(|catalog| Ok(catalog_named(catalog)?.cover_source_name().to_string()))
        .collect::<Result<Vec<_>, DbError>>()?;
    // A phone's gallery says nothing about catalogs, so it leaves these two
    // columns of the row out.
    #[cfg(not(desktop))]
    let _ = (row.pending, row.catalog_linked);
    let total = bae_store::query::to_u32(row.total, "a gallery's total")?;
    let cover = cover_key(&groups);
    let shown = BridgeReleaseShown::of(&groups, total, focus);
    let keeps_discogs_line = groups.iter().any(|group| group.discogs_page.is_some());
    Ok(BridgeReleaseGallery {
        groups,
        #[cfg(desktop)]
        pending,
        #[cfg(desktop)]
        catalog_linked: row.catalog_linked,
        #[cfg(desktop)]
        waiting: row.waiting,
        cover,
        shows_strip: total > 1 || row.waiting,
        keeps_discogs_line,
        shown,
    })
}

/// Follow the gallery of the release the request names, from none, shown on
/// the picture it focuses. `downloads_catalogs` says whether this device
/// downloads catalog pictures, which phones do not: without it the gallery
/// has no catalog group and awaits no list. Another release or focus is a new
/// request on the same query.
pub(crate) fn subscribe_release_gallery(
    store: &Store,
    downloads_catalogs: bool,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgeReleaseGalleryRequest>,
    Option<BridgeReleaseGallerySnapshot>,
    DbError,
> {
    #[cfg(not(desktop))]
    let bugs = store.bug_sink();
    store
        .subscribe_reconfigurable(None::<BridgeReleaseGalleryRequest>, move |request| {
            Ok(coven::Maybe::new(request.clone(), move |request: &BridgeReleaseGalleryRequest| {
                ReleaseGalleryReadParams {
                    release: request.release_id.clone(),
                    catalogs: downloads_catalogs,
                }
            }))
        })
        .process(move |_, rows| {
            let Some((request, rows)) = rows else {
                return Ok(None);
            };
            let gallery = bae_store::at_most_one::<ReleaseGalleryReadParams, _>(rows)?
                .map(|row| {
                    gallery_of(
                        &request.release_id,
                        row,
                        request.focus.as_ref(),
                        #[cfg(not(desktop))]
                        bugs.as_ref(),
                    )
                })
                .transpose()?;
            Ok(Some(BridgeReleaseGallerySnapshot { request: request.clone(), gallery }))
        })
}

#[cfg(test)]
#[path = "release_gallery_tests.rs"]
mod tests;
