//! The part of a candidate's picker statement that lists its covers by
//! section, and reads them into a gallery.

use super::*;
use crate::folder_scanner::FileVersion;
use bae_types::gallery_shown::{GalleryGroup, GalleryGroupKind};

// The part of a candidate's picker statement that lists its covers, over the
// caller's `items`: one row for each cover it shows, with its section's rank
// (1 a catalog's, 2 an image file, 3 an embedded picture), its place in the
// section, its key's kind and value, whether it is the candidate's own cover,
// and the cover as an [`ItemJson`]. The one row holds each section's covers in
// order as a JSON array, and `chosen`, the key of the candidate's own cover,
// when it shows it.
coven::fragment!(
    PickerWalk
    with items(
        rank INTEGER, pos INTEGER, kind TEXT, key TEXT, preferred INTEGER, item TEXT
    ) {
        remote: String,
        files: String,
        embedded: String,
        chosen: Option<String>
    },
    r#"
    SELECT json_group_array(json(i.item) ORDER BY i.pos) FILTER (WHERE i.rank = 1) AS remote,
           json_group_array(json(i.item) ORDER BY i.pos) FILTER (WHERE i.rank = 2) AS files,
           json_group_array(json(i.item) ORDER BY i.pos) FILTER (WHERE i.rank = 3) AS embedded,
           MAX(CASE WHEN i.preferred THEN json_object('kind', i.kind, 'key', i.key) END)
               AS chosen
    FROM items AS i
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

/// The catalogs' covers in a JSON array of [`ItemJson`]s, as one group for
/// each catalog in the order the catalogs first appear.
fn catalog_groups(
    json: &str,
    candidate: &crate::CandidateKey,
) -> Result<Vec<GalleryGroup<GalleryCover>>, DbError> {
    let mut catalogs: Vec<(Catalog, Vec<GalleryCover>)> = Vec::new();
    for item in items(json)? {
        let ItemJson::Remote { cover } = &item else {
            return Err(DbError::unreadable("a catalog cover's kind", json));
        };
        let source = cover.source;
        let cover = item.cover(candidate)?;
        match catalogs.iter_mut().find(|(known, _)| *known == source) {
            Some((_, covers)) => covers.push(cover),
            None => catalogs.push((source, vec![cover])),
        }
    }
    Ok(catalogs
        .into_iter()
        .filter_map(|(catalog, covers)| {
            let kind =
                GalleryGroupKind::Catalog { source_name: catalog.cover_source_name().to_string() };
            GalleryGroup::drawn(kind, false, covers)
        })
        .collect())
}

impl PickerWalk {
    /// The gallery these columns hold, for the picker of the candidate at
    /// `candidate`, whose last fetch stored `fetched` as its `linked` column.
    pub(super) fn gallery(
        self,
        fetched: Option<bool>,
        candidate: &crate::CandidateKey,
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
        let mut groups = catalog_groups(&self.remote, candidate)?;
        groups.extend(GalleryGroup::drawn(
            GalleryGroupKind::ReleaseFiles,
            false,
            covers(&self.files, candidate)?,
        ));
        groups.extend(GalleryGroup::drawn(
            GalleryGroupKind::Embedded,
            false,
            covers(&self.embedded, candidate)?,
        ));
        Ok(CoverGallery { fetch: CoverFetch::of_column(fetched), groups, chosen, shown: None })
    }
}
