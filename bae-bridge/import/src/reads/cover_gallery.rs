//! The covers a candidate's cover picker offers, as one statement reads them:
//! the covers its link's catalogs offer, the images of its folder and the
//! pictures its audio embeds, each source's covers in order, and the cover its
//! draft chose.

use crate::types::{
    BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeCoverGallerySnapshot, BridgeCoverGroup,
    BridgeCoverItemLabel, BridgeCoverShown, BridgeGalleryCover,
};
use bae_bridge_shared::{
    BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverImageType, BridgeCoverKey,
    BridgeCoverLabel, BridgeCoverSelection, BridgeGalleryGroupKind, BridgeGalleryNeighbours,
};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverImageType, RemoteCover};
use bae_import::folder_scanner::FileVersion;
use bae_import::{CoverImageSource, CoverSelection, ImportPicture};
use bae_store::{DbError, Store};
use bae_types::gallery_shown::GalleryShown;

// The part of a candidate's picker statement that lists its covers, over the
// caller's `items`: one row for each cover it shows, with its section's rank
// (1 a catalog's, 2 an image file, 3 an embedded picture), its place in the
// section, whether it is the candidate's own cover, and the cover as an
// [`ItemJson`]. The one row holds what the picker draws,
// each cover as a [`PictureJson`]:
// `remote`, each catalog's `count` and covers in order, the catalogs in the
// order they first appear; `files` and `embedded`, each section's covers in
// order, none when it has none, with `file_count` and `embedded_count`; and
// `total`, how many covers there are.
coven::fragment!(
    PickerWalk
    with items(rank INTEGER, pos INTEGER, preferred INTEGER, item TEXT) {
        remote: String,
        files: Option<String>,
        file_count: i64,
        embedded: Option<String>,
        embedded_count: i64,
        total: i64
    },
    r#"
    WITH pictures AS (
        SELECT i.rank, i.pos,
               json_set(i.item, '$.is_cover',
                        json(CASE WHEN i.preferred THEN 'true' ELSE 'false' END)) AS item
        FROM items AS i),
    catalogs AS (
        SELECT json_extract(i.item, '$.cover.source.catalog') AS catalog, MIN(i.pos) AS first,
               COUNT(*) AS n, json_group_array(json(i.item) ORDER BY i.pos) AS covers
        FROM pictures AS i
        WHERE i.rank = 1
        GROUP BY json_extract(i.item, '$.cover.source.catalog'))
    SELECT (SELECT json_group_array(json_object('catalog', catalogs.catalog, 'count', catalogs.n,
                                                'covers', json(catalogs.covers))
                                    ORDER BY catalogs.first)
            FROM catalogs) AS remote,
           (SELECT NULLIF(json_group_array(json(i.item) ORDER BY i.pos), '[]')
            FROM pictures AS i WHERE i.rank = 2) AS files,
           (SELECT COUNT(*) FROM items AS i WHERE i.rank = 2) AS file_count,
           (SELECT NULLIF(json_group_array(json(i.item) ORDER BY i.pos), '[]')
            FROM pictures AS i WHERE i.rank = 3) AS embedded,
           (SELECT COUNT(*) FROM items AS i WHERE i.rank = 3) AS embedded_count,
           (SELECT COUNT(*) FROM items) AS total
"#
);

// The gallery of the candidate `:key`. `catalog_linked` is what the last fetch
// of its covers found for the link it still has, and with no such fetch,
// whether it has a link to a catalog's release or album. The candidate's own
// cover is the one its draft chose.
coven::read!(
    CandidateGallery(key: bae_import::CandidateKey) { catalog_linked: bool },
    r#"
    WITH scanned AS (
        SELECT scan.*
        FROM @bae_import_tables::folder_scans::row_fragments::ScanContent AS scan
        WHERE scan.candidate_key = :key
        LIMIT 1
    ),
    own AS (
        SELECT cover.*
        FROM @bae_import_tables::import_state::listed_fragments::ListedCover AS cover
    ),
    chosen (kind, key) AS (
        SELECT CASE own.cover_kind WHEN 'local' THEN 'file' ELSE own.cover_kind END,
               COALESCE(own.cover_file_id, own.cover_embedded_hash, own.cover_url)
        FROM scanned
        CROSS JOIN own ON own.cover_hash = scanned.content_hash
    ),
    shown (rank, pos, kind, key, item) AS (
        SELECT 1, offered.position, 'remote', json_extract(offered.cover, '$.image.url'),
               json_object('kind', 'remote', 'cover', json(offered.cover))
        FROM @bae_import_tables::import_state::cover_fetch::CandidateCatalogCovers(
            keys: (SELECT :key AS candidate_key)) AS offered
        UNION ALL
        SELECT 2, file.position, 'file', file.relative_path,
               json_object('kind', 'folder_file', 'id', file.relative_path,
                           'path', hex(file.absolute_path), 'size', file.size,
                           'modified_at_ns', file.modified_at_ns)
        FROM @bae_import_tables::folder_scans::row_fragments::ShowableArtwork AS file
        WHERE file.candidate_key = :key
        UNION ALL
        SELECT 3, picture.entry_position, 'embedded', picture.entry_hash,
               json_object('kind', 'candidate_embedded', 'hash', picture.entry_hash,
                           'picture_type', picture.entry_picture_type,
                           'file_count', picture.entry_file_count)
        FROM @bae_import_tables::folder_scans::row_fragments::CandidateEmbeddedPictureEntries
            AS picture
        WHERE picture.candidate_key = :key
    )
    SELECT COALESCE(
               (SELECT standing.linked
                FROM @bae_import_tables::import_state::cover_fetch::CandidateCoverFetchStanding(
                    keys: (SELECT :key AS candidate_key)) AS standing),
               EXISTS (SELECT 1
                       FROM scanned
                       CROSS JOIN
                           @bae_import_tables::import_state::cover_fetch::CandidateCoverLink
                           AS link ON link.link_hash = scanned.content_hash)) AS catalog_linked,
           walk.*
    FROM @crate::reads::cover_gallery::PickerWalk(
        items: (
            SELECT shown.rank, shown.pos,
                   EXISTS (SELECT 1 FROM chosen
                           WHERE (chosen.kind, chosen.key) = (shown.kind, shown.key)),
                   shown.item
            FROM shown
        )) AS walk
"#
);

/// One cover as a picker's statement returns it.
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum ItemJson {
    /// A cover a fetch stored, or one the candidate's linked pressing offers
    /// while bae read the draft from it.
    Remote { cover: RemoteCover },
    /// An embedded picture of the candidate's audio.
    CandidateEmbedded { hash: String, picture_type: String, file_count: u32 },
    /// An image of the candidate's folder, at the version the scan read.
    FolderFile {
        id: String,
        #[serde(deserialize_with = "bae_store::path_column::from_hex")]
        path: std::path::PathBuf,
        size: u64,
        modified_at_ns: i64,
    },
}

/// One cover of a picker's sections, and whether it is the cover the
/// candidate's draft chose.
#[derive(serde::Deserialize)]
struct PictureJson {
    is_cover: bool,
    #[serde(flatten)]
    item: ItemJson,
}

impl PictureJson {
    /// The cover this is in the picker of the candidate at `candidate`.
    fn cover(self, candidate: &[u8]) -> Result<BridgeGalleryCover, DbError> {
        let Self { is_cover, item } = self;
        let (key, image, label, selection, discogs_page) = match item {
            ItemJson::Remote { cover } => (
                BridgeCoverKey::Remote { url: cover.image.url.clone() },
                CoverImageSource::Remote { image: cover.image.clone() },
                BridgeCoverItemLabel::Remote {
                    source_name: cover.source.catalog().cover_source_name().to_string(),
                    label: BridgeCoverLabel::from_core(cover.label),
                },
                CoverSelection::Remote(cover.image, cover.source.catalog()),
                cover.source.discogs_page().cloned(),
            ),
            ItemJson::CandidateEmbedded { hash, picture_type, file_count } => {
                let picture_type = CoverImageType::from_key(&picture_type).ok_or_else(|| {
                    DbError::unreadable("an embedded picture's type", picture_type)
                })?;
                (
                    BridgeCoverKey::Embedded { hash: hash.clone() },
                    CoverImageSource::Import(ImportPicture::Embedded {
                        candidate: candidate.to_vec().into(),
                        hash: hash.clone(),
                    }),
                    BridgeCoverItemLabel::Embedded {
                        picture_type: BridgeCoverImageType::from_core(picture_type),
                        file_count,
                    },
                    CoverSelection::Embedded(hash),
                    None,
                )
            }
            ItemJson::FolderFile { id, path, size, modified_at_ns } => (
                BridgeCoverKey::File { file_id: id.clone() },
                CoverImageSource::Import(ImportPicture::Folder {
                    file: FileVersion { path, size, modified_at_ns },
                }),
                BridgeCoverItemLabel::File { name: id.clone() },
                CoverSelection::Local(id),
                None,
            ),
        };
        let image = BridgeCoverImageSource::from_core(image);
        let choice = BridgeCoverChoice::of(is_cover, BridgeCoverSelection::from_core(selection));
        Ok(BridgeGalleryCover { key, image, label, choice, discogs_page })
    }
}

/// The covers of `pictures`, in the picker of the candidate at `candidate`.
fn covers(
    pictures: Vec<PictureJson>,
    candidate: &[u8],
) -> Result<Vec<BridgeGalleryCover>, DbError> {
    pictures.into_iter().map(|picture| picture.cover(candidate)).collect()
}

/// The JSON column `json` of the statement, which `what` names.
fn parsed<T: serde::de::DeserializeOwned>(what: &str, json: &str) -> Result<T, DbError> {
    serde_json::from_str(json).map_err(|error| DbError::unreadable_json(what, json, error))
}

/// One catalog of a picker's statement: its covers, counted.
#[derive(serde::Deserialize)]
struct CatalogJson {
    catalog: Catalog,
    count: u32,
    covers: Vec<PictureJson>,
}

/// The key of the cover of `groups` that is the candidate's own.
fn cover_key(groups: &[BridgeCoverGroup]) -> Option<BridgeCoverKey> {
    groups
        .iter()
        .flat_map(|group| &group.pictures)
        .find(|cover| cover.choice == BridgeCoverChoice::Cover)
        .map(|cover| cover.key.clone())
}

impl BridgeCoverShown {
    /// What a candidate's picker of `groups`, which has `total` covers, shows:
    /// the cover `focus` names while the picker has it, otherwise the
    /// candidate's own cover, otherwise the first.
    pub fn of(
        groups: &[BridgeCoverGroup],
        total: u32,
        focus: Option<&BridgeCoverKey>,
    ) -> Option<Self> {
        let listed: Vec<(&BridgeGalleryGroupKind, &BridgeGalleryCover)> = groups
            .iter()
            .flat_map(|group| group.pictures.iter().map(move |cover| (&group.kind, cover)))
            .collect();
        let chosen = cover_key(groups);
        GalleryShown::of(&listed, total, |cover| cover.key.clone(), focus, chosen.as_ref()).map(
            |shown| Self {
                picture: shown.picture,
                group: shown.group,
                position: shown.position,
                total: shown.total,
                neighbours: shown
                    .neighbours
                    .map(|around| BridgeGalleryNeighbours::from_core(around, |key| key)),
            },
        )
    }
}

/// What the picker of `gallery` shows for a request that focuses `focus`,
/// which an app's fake of core answers the request with.
#[cfg(feature = "test-hooks")]
#[uniffi::export]
pub fn bridge_fake_cover_gallery_shown(
    gallery: BridgeCoverGallery,
    focus: Option<BridgeCoverKey>,
) -> Option<BridgeCoverShown> {
    let total = gallery.groups.iter().map(|group| group.count).sum();
    BridgeCoverShown::of(&gallery.groups, total, focus.as_ref())
}

/// The gallery the statement's row says, for the picker of the candidate at
/// `candidate`, shown on the cover `focus` names while the picker has it.
fn gallery_of(
    candidate: &[u8],
    row: CandidateGalleryRow,
    focus: Option<&BridgeCoverKey>,
) -> Result<BridgeCoverGallery, DbError> {
    let CandidateGalleryRow { catalog_linked, walk } = row;
    let mut groups = Vec::<BridgeCoverGroup>::new();
    for group in parsed::<Vec<CatalogJson>>("a picker's catalogs", &walk.remote)? {
        let pictures = covers(group.covers, candidate)?;
        groups.push(BridgeCoverGroup {
            kind: BridgeGalleryGroupKind::Catalog {
                source_name: group.catalog.cover_source_name().to_string(),
            },
            count: group.count,
            discogs_page: pictures.first().and_then(|picture| picture.discogs_page.clone()),
            pictures,
        });
    }
    for (kind, json, counted) in [
        (
            BridgeGalleryGroupKind::ReleaseFiles,
            walk.files,
            ("a picker's file count", walk.file_count),
        ),
        (
            BridgeGalleryGroupKind::Embedded,
            walk.embedded,
            ("a picker's embedded count", walk.embedded_count),
        ),
    ] {
        if let Some(json) = json {
            groups.push(BridgeCoverGroup {
                kind,
                count: bae_store::query::to_u32(counted.1, counted.0)?,
                discogs_page: None,
                pictures: covers(parsed("a picker's covers", &json)?, candidate)?,
            });
        }
    }
    let total = bae_store::query::to_u32(walk.total, "a picker's total")?;
    let shown = BridgeCoverShown::of(&groups, total, focus);
    let keeps_discogs_line = groups.iter().any(|group| group.discogs_page.is_some());
    Ok(BridgeCoverGallery {
        catalog_linked,
        groups,
        shows_strip: total > 1,
        keeps_discogs_line,
        shown,
    })
}

/// Follow the covers that the picker shows for the candidate a request names,
/// or nothing, which is what it starts with, shown on the cover the request
/// focuses. Another candidate or focus is a new request on the same query, and
/// coven reruns the query when a write changes the fetched covers, or the
/// candidate's link, draft or folder.
pub(crate) fn subscribe_cover_gallery(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgeCoverGalleryRequest>,
    Option<BridgeCoverGallerySnapshot>,
    DbError,
> {
    store
        .subscribe_reconfigurable(None, |request: &Option<BridgeCoverGalleryRequest>| {
            Ok(coven::Maybe::new(request.clone(), |request: &BridgeCoverGalleryRequest| {
                CandidateGalleryParams { key: request.candidate_key.clone().into() }
            }))
        })
        .process(|_, rows| {
            let Some((request, rows)) = rows else {
                return Ok(None);
            };
            let row = bae_store::exactly_one::<CandidateGalleryParams, _>(rows)?;
            let gallery = gallery_of(&request.candidate_key, row, request.focus.as_ref())?;
            Ok(Some(BridgeCoverGallerySnapshot { request: request.clone(), gallery }))
        })
}

#[cfg(test)]
#[path = "cover_gallery_tests.rs"]
mod tests;
