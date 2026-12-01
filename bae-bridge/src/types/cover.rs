use super::BridgeCoverKey;

/// What this device knows of the catalog covers of the import candidate a
/// picker shows.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeCoverFetch {
    /// No fetch has stored an answer yet.
    NotFetched,
    /// The candidate names no catalog release, so there is nothing to offer.
    Unlinked,
    /// The candidate names a catalog release, and the last fetch stored the
    /// covers its catalogs offered, which can be none.
    Linked,
}

mirror_enum! {
    BridgeCoverFetch = bae_import::CoverFetch,
    from_core: pub(crate) fn,
    variants: { NotFetched, Unlinked, Linked },
}

/// What names a cover in a candidate's picker, which the app words, and what
/// saving it selects.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeCoverItemLabel {
    /// An image file of the folder, by its name there.
    File { name: String, selection: super::BridgeCoverSelection },
    /// A picture embedded in the tags of the folder's audio: what the tag that
    /// first holds it says it shows, and the number of audio files that hold
    /// it.
    Embedded {
        picture_type: super::BridgeCoverImageType,
        file_count: u32,
        selection: super::BridgeCoverSelection,
    },
    /// A cover a catalog offers: the service that serves it, and what it shows.
    Remote {
        source_name: String,
        label: super::BridgeCoverLabel,
        types: Vec<super::BridgeCoverImageType>,
        selection: super::BridgeCoverSelection,
    },
}

impl BridgeCoverKey {
    /// The key of a cover of a candidate's picker or of a release editor's
    /// image.
    pub(crate) fn from_core(key: bae_import::CoverKey) -> Self {
        match key {
            bae_import::CoverKey::Remote(url) => Self::Remote { url },
            bae_import::CoverKey::File(file_id) => Self::File { file_id },
            bae_import::CoverKey::Embedded(hash) => Self::Embedded { hash },
        }
    }
}

/// One cover the picker shows: its key, where its image comes from, and its
/// label, which holds what saving it selects.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeGalleryCover {
    pub key: BridgeCoverKey,
    pub image: super::BridgeCoverImageSource,
    pub label: BridgeCoverItemLabel,
}

/// The covers of one source of a candidate's picker: its kind, and how many
/// there are.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverGroup {
    pub kind: super::BridgeGalleryGroupKind,
    pub count: u32,
    pub pictures: Vec<BridgeGalleryCover>,
}

/// The cover a candidate's picker shows, the source it is in, its place among
/// all its covers counted from zero, how many there are, and the covers around
/// it. A lone cover has no neighbours.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverShown {
    pub picture: BridgeGalleryCover,
    pub group: super::BridgeGalleryGroupKind,
    pub position: u32,
    pub total: u32,
    pub neighbours: Option<super::BridgeGalleryNeighbours>,
}

/// An import candidate's cover picker in the groups to draw: one for each
/// catalog that offered covers, then the folder's image files and the
/// embedded pictures, each in the order the picker lists them. A source with
/// no covers has no group. `shown` is the cover the request focused, or the
/// candidate's own cover, or the first.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverGallery {
    pub fetch: BridgeCoverFetch,
    pub groups: Vec<BridgeCoverGroup>,
    /// Whether the lightbox shows its strip.
    pub shows_strip: bool,
    pub shown: Option<BridgeCoverShown>,
}

impl BridgeCoverKey {
    /// The key of a cover of a candidate's picker that this key names, which
    /// the saved cover does not name.
    pub(crate) fn into_import(self) -> Option<bae_import::CoverKey> {
        match self {
            Self::Saved => None,
            Self::Remote { url } => Some(bae_import::CoverKey::Remote(url)),
            Self::File { file_id } => Some(bae_import::CoverKey::File(file_id)),
            Self::Embedded { hash } => Some(bae_import::CoverKey::Embedded(hash)),
        }
    }
}

impl BridgeCoverGallery {
    pub(crate) fn from_core(gallery: bae_import::CoverGallery) -> Self {
        Self {
            fetch: BridgeCoverFetch::from_core(gallery.fetch),
            shows_strip: gallery.shows_strip,
            groups: gallery
                .groups
                .into_iter()
                .map(|group| BridgeCoverGroup {
                    kind: super::BridgeGalleryGroupKind::from_core(group.kind),
                    count: group.count,
                    pictures: group
                        .pictures
                        .into_iter()
                        .map(BridgeGalleryCover::from_core)
                        .collect(),
                })
                .collect(),
            shown: gallery.shown.map(|shown| BridgeCoverShown {
                picture: BridgeGalleryCover::from_core(shown.picture),
                group: super::BridgeGalleryGroupKind::from_core(shown.group),
                position: shown.position,
                total: shown.total,
                neighbours: shown.neighbours.map(|around| {
                    super::BridgeGalleryNeighbours::from_core(around, BridgeCoverKey::from_core)
                }),
            }),
        }
    }
}

impl BridgeGalleryCover {
    fn from_core(cover: bae_import::GalleryCover) -> Self {
        Self {
            key: BridgeCoverKey::from_core(cover.key),
            image: super::BridgeCoverImageSource::from_core(cover.image),
            label: match cover.label {
                bae_import::GalleryLabel::File { name, selection } => BridgeCoverItemLabel::File {
                    name,
                    selection: super::BridgeCoverSelection::from_core(selection),
                },
                bae_import::GalleryLabel::Embedded { picture_type, file_count, selection } => {
                    BridgeCoverItemLabel::Embedded {
                        picture_type: super::BridgeCoverImageType::from_core(picture_type),
                        file_count,
                        selection: super::BridgeCoverSelection::from_core(selection),
                    }
                }
                bae_import::GalleryLabel::Remote { label, source, selection } => {
                    BridgeCoverItemLabel::Remote {
                        source_name: source.cover_source_name().to_string(),
                        types: label
                            .image_types()
                            .into_iter()
                            .map(super::BridgeCoverImageType::from_core)
                            .collect(),
                        label: super::BridgeCoverLabel::from_core(label),
                        selection: super::BridgeCoverSelection::from_core(selection),
                    }
                }
            },
        }
    }
}

/// What a read of a candidate's picker was asked: whose covers, and the cover
/// the person focused.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverGalleryRequest {
    pub candidate_key: Vec<u8>,
    pub focus: Option<BridgeCoverKey>,
}

/// One value the read delivered: the request it answered, and its picker's
/// covers.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverGallerySnapshot {
    pub request: BridgeCoverGalleryRequest,
    pub gallery: BridgeCoverGallery,
}
