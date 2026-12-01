//! A release's gallery: every picture it can show, grouped by where each
//! comes from, read through one live subscription whose release changes in
//! place. The groups are the release's image files, the pictures embedded in
//! its audio, and one for each catalog that offered pictures, in that order,
//! with the saved cover first when none of them is it. Every platform's
//! gallery draws it.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverImageType, RemoteCover};
use bae_records::ImageRef;
use bae_types::gallery_shown::{GalleryGroup, GalleryGroupKind, GalleryShown};

/// What one picture of a release is, and so what names it and where its
/// bytes come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleasePictureKind {
    /// bae's own copy of the saved cover.
    Saved { image: ImageRef },
    /// One of the release's image files.
    File { file_id: String, name: String },
    /// A picture embedded in the tags of the release's audio: its id and
    /// hash, what the tag that first holds it says it shows, and the number
    /// of audio files that hold it.
    Embedded { picture_id: String, hash: String, picture_type: CoverImageType, file_count: u32 },
    /// A picture a catalog offered, which this device lists from its last
    /// fetch.
    Catalog { cover: RemoteCover },
}

/// What names one picture among a release's pictures: the saved cover's own
/// entry, an image file by its id, an embedded picture by its hash, or a
/// catalog's picture by its address.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PictureKey {
    Saved,
    File(String),
    Embedded(String),
    Remote(String),
}

impl ReleasePictureKind {
    /// The key that names the picture among the release's pictures.
    pub fn key(&self) -> PictureKey {
        match self {
            Self::Saved { .. } => PictureKey::Saved,
            Self::File { file_id, .. } => PictureKey::File(file_id.clone()),
            Self::Embedded { hash, .. } => PictureKey::Embedded(hash.clone()),
            Self::Catalog { cover } => PictureKey::Remote(cover.image.url.clone()),
        }
    }
}

/// One picture of a release's gallery, and whether it is the release's saved
/// cover: the saved cover's picture is the one its own entry shows, so the
/// gallery lists it once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleasePicture {
    pub kind: ReleasePictureKind,
    pub is_cover: bool,
}

/// A release's pictures by source, as the statement returns them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseGallery {
    /// The groups, in the sheet's order: the saved cover when no picture is
    /// it, the image files, the embedded pictures, then each catalog that
    /// has pictures to draw. A group `waits` while this device has no stored
    /// list of the release's catalog pictures: it then holds only the saved
    /// cover, the catalog's own.
    pub groups: Vec<GalleryGroup<ReleasePicture>>,
    /// The source names of the catalogs this device waits for and has no
    /// picture of: the lightbox's strip names each with a spinner.
    pub pending: Vec<String>,
    /// Whether this device still waits for a catalog's list of pictures.
    pub waiting: bool,
    /// Whether a catalog links the release: what the last fetch found, or
    /// while this device has no stored list, whether the release's records
    /// name a catalog that offers pictures. A release no catalog links has
    /// no catalog pictures to wait for.
    pub catalog_linked: bool,
    /// The key of the picture that is the release's saved cover, when the
    /// gallery has one.
    pub cover: Option<PictureKey>,
    /// Whether the lightbox shows its strip: the gallery has more than one
    /// picture, or a catalog's list is still to arrive.
    pub shows_strip: bool,
    /// The picture the gallery shows: the one the request focused while the
    /// gallery has it, otherwise the saved cover, otherwise the first.
    pub shown: Option<GalleryShown<ReleasePicture, PictureKey>>,
}

impl ReleaseGallery {
    /// The gallery shown with `focus` focused, over `total` pictures.
    fn showing(mut self, focus: Option<&PictureKey>, total: u32) -> Self {
        let pictures: Vec<(&GalleryGroupKind, &ReleasePicture)> = self
            .groups
            .iter()
            .flat_map(|group| group.pictures.iter().map(move |picture| (&group.kind, picture)))
            .collect();
        let cover =
            pictures.iter().find(|(_, picture)| picture.is_cover).map(|(_, p)| p.kind.key());
        self.shown =
            GalleryShown::of(&pictures, total, |picture| picture.kind.key(), focus, cover.as_ref());
        self.cover = cover;
        self.shows_strip = total > 1 || self.waiting;
        self
    }
}

/// A read of a release's gallery: whose pictures, and the picture the person
/// focused, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseGalleryRequest {
    pub release_id: String,
    pub focus: Option<PictureKey>,
    /// Whether this device downloads catalog pictures, which phones do not:
    /// the gallery then has no catalog group and awaits no list.
    pub downloads_catalogs: bool,
}

/// What a read of a release's gallery delivered: the request it answered,
/// and its pictures, or `None` once the library holds no such release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseGallerySnapshot {
    pub request: ReleaseGalleryRequest,
    pub gallery: Option<ReleaseGallery>,
}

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
//
// A device that does not download catalog pictures (`:catalogs` false) has no
// catalog entry, no catalog group and no awaited list.
//
// Each entry names whether it is the release's saved cover.
coven::read!(
    writer ReleaseGalleryRead(release: String, catalogs: bool) {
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
               json_object('kind', 'saved', 'version', grouped_cover.version,
                           'is_cover', json('true'))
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
        SELECT json_object('kind', 'saved', 'version', made.version, 'is_cover', json('true'))
               AS item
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
                 EXISTS (SELECT 1 FROM groups WHERE NOT groups.listed)) AS catalog_linked
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    WHERE held.release_id = :release
"#
);

/// What a gallery statement's row holds: the saved cover, the image files
/// with their count, the embedded pictures with theirs, the catalogs, the
/// catalogs awaited, whether any is, the pictures' total and whether a
/// catalog links the release.
#[derive(Debug, Clone, PartialEq)]
struct GalleryRow {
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
}

/// One picture of a gallery's statement.
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum PictureJson {
    Saved {
        version: String,
        is_cover: bool,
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
    Catalog {
        cover: RemoteCover,
        is_cover: bool,
    },
}

/// One catalog of a gallery's statement.
#[derive(serde::Deserialize)]
struct CatalogJson {
    catalog: String,
    listed: bool,
    count: u32,
    pictures: Vec<PictureJson>,
}

impl PictureJson {
    fn picture(self, release_id: &str) -> Result<ReleasePicture, DbError> {
        let (kind, is_cover) = match self {
            Self::Saved { version, is_cover } => {
                let image = bae_records::cover_ref_at(release_id, version);
                (ReleasePictureKind::Saved { image }, is_cover)
            }
            Self::File { file_id, name, is_cover } => {
                (ReleasePictureKind::File { file_id, name }, is_cover)
            }
            Self::Embedded { picture_id, hash, picture_type, file_count, is_cover } => {
                let picture_type = CoverImageType::from_key(&picture_type).ok_or_else(|| {
                    DbError::unreadable("an embedded picture's type", picture_type)
                })?;
                (
                    ReleasePictureKind::Embedded { picture_id, hash, picture_type, file_count },
                    is_cover,
                )
            }
            Self::Catalog { cover, is_cover } => (ReleasePictureKind::Catalog { cover }, is_cover),
        };
        Ok(ReleasePicture { kind, is_cover })
    }
}

/// The pictures in the JSON array `json`.
fn pictures(json: &str, release_id: &str) -> Result<Vec<ReleasePicture>, DbError> {
    let pictures: Vec<PictureJson> = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json("a gallery's pictures", json, error))?;
    pictures.into_iter().map(|picture| picture.picture(release_id)).collect()
}

/// The source name of the catalog the stored `catalog` value names.
fn source_name(catalog: &str) -> Result<String, DbError> {
    catalog
        .parse::<Catalog>()
        .map(|catalog| catalog.cover_source_name().to_string())
        .map_err(|reason| DbError::unreadable("a gallery's catalog", reason))
}

/// What a gallery statement's row says, for the release `release_id`, and
/// the number of pictures it counted.
fn release_gallery(release_id: &str, row: GalleryRow) -> Result<(ReleaseGallery, u32), DbError> {
    let mut groups = Vec::new();
    if let Some(json) = row.cover {
        let cover = serde_json::from_str::<PictureJson>(&json)
            .map_err(|error| DbError::unreadable_json("a gallery's saved cover", &json, error))?
            .picture(release_id)?;
        groups.push(GalleryGroup {
            kind: GalleryGroupKind::Cover,
            count: 1,
            waiting: false,
            pictures: vec![cover],
        });
    }
    for (kind, json, counted) in [
        (GalleryGroupKind::ReleaseFiles, row.files, ("a gallery's file count", row.file_count)),
        (
            GalleryGroupKind::Embedded,
            row.embedded,
            ("a gallery's embedded count", row.embedded_count),
        ),
    ] {
        if let Some(json) = json {
            groups.push(GalleryGroup {
                kind,
                count: bae_store::query::to_u32(counted.1, counted.0)?,
                waiting: false,
                pictures: pictures(&json, release_id)?,
            });
        }
    }
    let catalogs: Vec<CatalogJson> = serde_json::from_str(&row.catalogs)
        .map_err(|error| DbError::unreadable_json("a gallery's catalogs", &row.catalogs, error))?;
    for group in catalogs {
        groups.push(GalleryGroup {
            kind: GalleryGroupKind::Catalog { source_name: source_name(&group.catalog)? },
            count: group.count,
            waiting: !group.listed,
            pictures: group
                .pictures
                .into_iter()
                .map(|picture| picture.picture(release_id))
                .collect::<Result<_, _>>()?,
        });
    }
    let pending: Vec<String> = serde_json::from_str(&row.pending).map_err(|error| {
        DbError::unreadable_json("a gallery's pending catalogs", &row.pending, error)
    })?;
    let gallery = ReleaseGallery {
        groups,
        pending: pending.iter().map(|catalog| source_name(catalog)).collect::<Result<_, _>>()?,
        waiting: row.waiting,
        catalog_linked: row.catalog_linked,
        cover: None,
        shows_strip: false,
        shown: None,
    };
    Ok((gallery, bae_store::query::to_u32(row.total, "a gallery's total")?))
}

/// The read of the gallery of the release `release_id` names.
fn release_gallery_read(release_id: &str, downloads_catalogs: bool) -> coven::ReadAs<GalleryRow> {
    let params =
        ReleaseGalleryReadParams { release: release_id.to_owned(), catalogs: downloads_catalogs };
    coven::ReadAs::new(params, |row| GalleryRow {
        cover: row.cover,
        files: row.files,
        file_count: row.file_count,
        embedded: row.embedded,
        embedded_count: row.embedded_count,
        catalogs: row.catalogs,
        pending: row.pending,
        waiting: row.waiting,
        total: row.total,
        catalog_linked: row.catalog_linked,
    })
}

impl LibraryViews {
    /// Follow the gallery of the release `initial` names, or none, shown on
    /// the picture it focuses. Another release or focus is a new request on
    /// the same query, and coven reruns the query when a write changes the
    /// release's files, embedded pictures, saved cover, records or stored
    /// catalog lists.
    pub fn subscribe_release_gallery(
        &self,
        initial: Option<ReleaseGalleryRequest>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<ReleaseGalleryRequest>,
        Option<ReleaseGallery>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |request| {
                Ok(coven::Maybe::new(request.clone(), |request: &ReleaseGalleryRequest| {
                    release_gallery_read(&request.release_id, request.downloads_catalogs)
                }))
            })
            .process(|_, rows| {
                let Some((request, rows)) = rows else {
                    return Ok(None);
                };
                Ok(bae_store::at_most_one::<coven::ReadAs<GalleryRow>, _>(rows)?
                    .map(|row| release_gallery(&request.release_id, row))
                    .transpose()?
                    .map(|(gallery, total)| gallery.showing(request.focus.as_ref(), total)))
            })
    }
}

#[cfg(test)]
#[path = "release_gallery_tests.rs"]
mod tests;
