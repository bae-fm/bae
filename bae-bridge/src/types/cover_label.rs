//! What a gallery slot or a catalog's cover is called, as typed pieces each
//! surface words from the catalog's messages: core sends no prose about an
//! image.

/// What a catalog offers a cover as.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCoverLabel {
    /// The catalog's lead image of one entity, or (`release_group`) the front
    /// image of the release group the album belongs to; `picture_type` is what
    /// the lead image shows.
    Lead { release_group: bool, picture_type: BridgeCoverImageType },
    /// One image of the catalog's own gallery of an entity, numbered from 1.
    Gallery {
        /// How the catalog refers to the entity (a Discogs release `r123`).
        reference: Option<String>,
        position: u32,
        types: Vec<BridgeCoverImageType>,
        comment: String,
    },
}

impl BridgeCoverLabel {
    pub(crate) fn from_core(label: bae_catalogs::remote_image::CoverLabel) -> Self {
        use bae_catalogs::remote_image::CoverLabel;
        match label {
            CoverLabel::Lead { release_group } => Self::Lead {
                release_group,
                picture_type: BridgeCoverImageType::from_core(CoverLabel::LEAD_TYPE),
            },
            CoverLabel::Gallery { reference, position, types, comment } => Self::Gallery {
                reference,
                position,
                types: types.into_iter().map(BridgeCoverImageType::from_core).collect(),
                comment,
            },
        }
    }
}

/// What an image of a release shows, by the Cover Art Archive's vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCoverImageType {
    Front,
    Back,
    Booklet,
    Medium,
    Obi,
    Spine,
    Track,
    Liner,
    Sticker,
    Poster,
    Watermark,
    Raw,
    Matrix,
    Top,
    Bottom,
    Tray,
    Other,
}

mirror_enum! {
    BridgeCoverImageType = bae_catalogs::remote_image::CoverImageType,
    from_core: pub(crate) fn,
    variants: {
        Front, Back, Booklet, Medium, Obi, Spine, Track, Liner, Sticker, Poster, Watermark, Raw,
        Matrix, Top, Bottom, Tray, Other,
    },
}

mirror_enum! {
    BridgeCoverImageType = bae_catalogs::remote_image::CoverImageType,
    into_core: pub(crate) fn,
    variants: {
        Front, Back, Booklet, Medium, Obi, Spine, Track, Liner, Sticker, Poster, Watermark, Raw,
        Matrix, Top, Bottom, Tray, Other,
    },
}

/// Localization key for the word an image type is called.
#[uniffi::export]
pub fn bridge_cover_image_type_key(image_type: BridgeCoverImageType) -> String {
    // The word is the one the library stores the type under.
    let word = image_type.into_core().key();
    format!("core.cover.image_type.{word}")
}

/// What a release's gallery slot is called: the surface words the cover; a
/// file is called by its original filename.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeGalleryLabel {
    Cover,
    File { name: String },
}

mirror_enum! {
    BridgeGalleryLabel = bae_views::album_detail::GalleryLabel,
    from_core: pub(crate) fn,
    variants: { Cover, File { name } },
}
