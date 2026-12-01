//! The part of a candidate's picker statement that lists its covers by
//! section, and reads them into a gallery.

use super::*;
use crate::folder_scanner::FileVersion;
use bae_types::gallery_shown::{GalleryGroup, GalleryGroupKind, GalleryShown};

// The part of a candidate's picker statement that lists its covers, over the
// caller's `items`: one row for each cover it shows, with its section's rank
// (1 a catalog's, 2 an image file, 3 an embedded picture), its place in the
// section, its key's kind and value, whether it is the candidate's own cover,
// and the cover as an [`ItemJson`]. The one row holds what the picker draws:
// `remote`, each catalog's `count` and covers in order, the catalogs in the
// order they first appear; `files` and `embedded`, each section's covers in
// order, none when it has none, with `file_count` and `embedded_count`;
// `total`, how many covers there are; and `chosen`, the key of the
// candidate's own cover, when it shows it.
coven::fragment!(
    PickerWalk
    with items(
        rank INTEGER, pos INTEGER, kind TEXT, key TEXT, preferred INTEGER, item TEXT
    ) {
        remote: String,
        files: Option<String>,
        file_count: i64,
        embedded: Option<String>,
        embedded_count: i64,
        total: i64,
        chosen: Option<String>
    },
    r#"
    WITH catalogs AS (
        SELECT json_extract(i.item, '$.cover.source') AS catalog, MIN(i.pos) AS first,
               COUNT(*) AS n, json_group_array(json(i.item) ORDER BY i.pos) AS covers
        FROM items AS i
        WHERE i.rank = 1
        GROUP BY json_extract(i.item, '$.cover.source'))
    SELECT (SELECT json_group_array(json_object('catalog', catalogs.catalog, 'count', catalogs.n,
                                                'covers', json(catalogs.covers))
                                    ORDER BY catalogs.first)
            FROM catalogs) AS remote,
           (SELECT NULLIF(json_group_array(json(i.item) ORDER BY i.pos), '[]')
            FROM items AS i WHERE i.rank = 2) AS files,
           (SELECT COUNT(*) FROM items AS i WHERE i.rank = 2) AS file_count,
           (SELECT NULLIF(json_group_array(json(i.item) ORDER BY i.pos), '[]')
            FROM items AS i WHERE i.rank = 3) AS embedded,
           (SELECT COUNT(*) FROM items AS i WHERE i.rank = 3) AS embedded_count,
           (SELECT COUNT(*) FROM items) AS total,
           (SELECT MAX(CASE WHEN i.preferred THEN json_object('kind', i.kind, 'key', i.key) END)
            FROM items AS i) AS chosen
"#
);

/// One cover as a picker's statement returns it.
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum ItemJson {
    /// A cover a fetch stored, or one the candidate's linked pressing offers
    /// while bae read the draft from it.
    Remote { cover: RemoteCover },
    /// An embedded picture of the candidate's audio.
    CandidateEmbedded { hash: String, picture_type: String, file_count: u32 },
    /// An image of the candidate's folder, at the version the scan read.
    FolderFile {
        id: String,
        #[serde(deserialize_with = "path_column::from_hex")]
        path: std::path::PathBuf,
        size: u64,
        modified_at_ns: i64,
    },
}

/// The key of a cover as a picker's statement returns it.
#[derive(serde::Deserialize)]
struct KeyJson {
    kind: String,
    key: Option<String>,
}

impl CoverKey {
    fn of_json(key: KeyJson) -> Result<Self, DbError> {
        match (key.kind.as_str(), key.key) {
            ("remote", Some(url)) => Ok(Self::Remote(url)),
            ("file", Some(id)) => Ok(Self::File(id)),
            ("embedded", Some(hash)) => Ok(Self::Embedded(hash)),
            (kind, key) => Err(DbError::unreadable("a gallery cover's key", (kind, key))),
        }
    }
}

impl ItemJson {
    /// The cover this item is in the picker of the candidate at `candidate`.
    fn cover(self, candidate: &crate::CandidateKey) -> Result<GalleryCover, DbError> {
        let picture_type = |key: &str| {
            bae_catalogs::remote_image::CoverImageType::from_key(key)
                .ok_or_else(|| DbError::unreadable("an embedded picture's type", key))
        };
        Ok(match self {
            Self::Remote { cover } => GalleryCover {
                key: CoverKey::Remote(cover.image.url.clone()),
                label: GalleryLabel::Remote {
                    label: cover.label,
                    source: cover.source,
                    selection: CoverSelection::Remote(cover.image.clone(), cover.source),
                },
                image: CoverImageSource::Remote { image: cover.image },
            },
            Self::CandidateEmbedded { hash, picture_type: stored_type, file_count } => {
                GalleryCover {
                    key: CoverKey::Embedded(hash.clone()),
                    label: GalleryLabel::Embedded {
                        picture_type: picture_type(&stored_type)?,
                        file_count,
                        selection: CoverSelection::Embedded(hash.clone()),
                    },
                    image: CoverImageSource::Import(crate::ImportPicture::Embedded {
                        candidate: candidate.clone(),
                        hash,
                    }),
                }
            }
            Self::FolderFile { id, path, size, modified_at_ns } => GalleryCover {
                key: CoverKey::File(id.clone()),
                label: GalleryLabel::File {
                    name: id.clone(),
                    selection: CoverSelection::Local(id),
                },
                image: CoverImageSource::Import(crate::ImportPicture::Folder {
                    file: FileVersion { path, size, modified_at_ns },
                }),
            },
        })
    }
}

/// The covers in a JSON array of [`ItemJson`]s.
fn covers(json: &str, candidate: &crate::CandidateKey) -> Result<Vec<GalleryCover>, DbError> {
    items(json)?.into_iter().map(|item| item.cover(candidate)).collect()
}

fn items(json: &str) -> Result<Vec<ItemJson>, DbError> {
    serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json("a picker's covers", json, error))
}

/// One catalog of a picker's statement: its covers, counted.
#[derive(serde::Deserialize)]
struct CatalogJson {
    catalog: Catalog,
    count: u32,
    covers: Vec<ItemJson>,
}

/// A count a statement returned.
fn count(column: &str, value: i64) -> Result<u32, DbError> {
    u32::try_from(value).map_err(|error| DbError::unreadable(column, (value, error)))
}

impl PickerWalk {
    /// The gallery these columns hold, for the picker of the candidate at
    /// `candidate`, whose last fetch stored `fetched` as its `linked` column,
    /// shown on the cover `focus` names.
    pub(super) fn gallery(
        self,
        fetched: Option<bool>,
        candidate: &crate::CandidateKey,
        focus: Option<&CoverKey>,
    ) -> Result<CoverGallery, DbError> {
        let chosen = self
            .chosen
            .map(|json| {
                let key: KeyJson = serde_json::from_str(&json).map_err(|error| {
                    DbError::unreadable_json("a picker's chosen cover", &json, error)
                })?;
                CoverKey::of_json(key)
            })
            .transpose()?;
        let catalogs: Vec<CatalogJson> = serde_json::from_str(&self.remote).map_err(|error| {
            DbError::unreadable_json("a picker's catalogs", &self.remote, error)
        })?;
        let mut groups = Vec::new();
        for group in catalogs {
            groups.push(GalleryGroup {
                kind: GalleryGroupKind::Catalog {
                    source_name: group.catalog.cover_source_name().to_string(),
                },
                count: group.count,
                waiting: false,
                pictures: group
                    .covers
                    .into_iter()
                    .map(|item| item.cover(candidate))
                    .collect::<Result<_, _>>()?,
            });
        }
        for (kind, json, counted) in [
            (
                GalleryGroupKind::ReleaseFiles,
                self.files,
                ("a picker's file count", self.file_count),
            ),
            (
                GalleryGroupKind::Embedded,
                self.embedded,
                ("a picker's embedded count", self.embedded_count),
            ),
        ] {
            if let Some(json) = json {
                groups.push(GalleryGroup {
                    kind,
                    count: count(counted.0, counted.1)?,
                    waiting: false,
                    pictures: covers(&json, candidate)?,
                });
            }
        }
        let total = count("a picker's total", self.total)?;
        let covers: Vec<(&GalleryGroupKind, &GalleryCover)> = groups
            .iter()
            .flat_map(|group| group.pictures.iter().map(move |cover| (&group.kind, cover)))
            .collect();
        let shown =
            GalleryShown::of(&covers, total, |cover| cover.key.clone(), focus, chosen.as_ref());
        Ok(CoverGallery { fetch: CoverFetch::of_column(fetched), groups, chosen, shown })
    }
}
