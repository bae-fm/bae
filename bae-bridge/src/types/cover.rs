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

/// An import candidate's cover picker: the catalogs' covers, the folder's
/// image files and the embedded pictures, each in the order the picker lists
/// them, and the key of the candidate's own cover while the picker shows it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverGallery {
    pub fetch: BridgeCoverFetch,
    pub remote: Vec<BridgeGalleryCover>,
    pub files: Vec<BridgeGalleryCover>,
    pub embedded: Vec<BridgeGalleryCover>,
    pub chosen: Option<BridgeCoverKey>,
}

impl BridgeCoverGallery {
    pub(crate) fn from_core(gallery: bae_import::CoverGallery) -> Self {
        let covers = |covers: Vec<bae_import::GalleryCover>| {
            covers.into_iter().map(BridgeGalleryCover::from_core).collect()
        };
        Self {
            fetch: BridgeCoverFetch::from_core(gallery.fetch),
            remote: covers(gallery.remote),
            files: covers(gallery.files),
            embedded: covers(gallery.embedded),
            chosen: gallery.chosen.map(BridgeCoverKey::from_core),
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
                        label: super::BridgeCoverLabel::from_core(label),
                        selection: super::BridgeCoverSelection::from_core(selection),
                    }
                }
            },
        }
    }
}

/// One value the read delivered: the candidate it answered, and its picker's
/// covers.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverGallerySnapshot {
    pub candidate_key: Option<Vec<u8>>,
    pub gallery: Option<BridgeCoverGallery>,
}
