//! What the sources a person's linked records give the person's editor, and
//! the artists a catalog lists under a name.

/// A source a person's fields can take a value from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFetchedSource {
    MusicBrainz,
    Discogs,
    Wikipedia,
    /// Wikimedia Commons, which gives pictures only.
    Commons,
}
mirror_enum! { BridgeFetchedSource = bae_catalogs::person_sources::FetchedSource,
    from_core: pub(crate) fn,
    variants: { MusicBrainz, Discogs, Wikipedia, Commons },
}

/// What a source gives a field.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFieldValue {
    /// The name, or the bio in the shown language.
    Text { text: String },
    /// The links for the shown language, in the order the source gives them.
    Links { urls: Vec<String> },
}

/// Where one source's answer for a field stands.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMenuRowState {
    Asking,
    /// The source's value for the field, which a pick fills the field with.
    Gives {
        value: BridgeFieldValue,
    },
    /// The source answered with nothing for the field, which its row shows
    /// as none.
    Nothing,
    /// The source is Discogs, which is not asked without a stored key.
    NeedsKey,
}

/// One row of a field's source menu.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMenuRow {
    /// The source a pick of the row stores for the field.
    pub source: crate::types::BridgePersonSource,
    pub state: BridgeMenuRowState,
}

/// A field's source menu: a row for each source that can be asked, in the
/// order sources show, and the sources that could not be reached, which the
/// menu names in one line ("bae can't reach Wikipedia or Discogs offline, so
/// the bio stays as it is.") and gives no row.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFieldMenu {
    pub rows: Vec<BridgeMenuRow>,
    pub unreachable: Vec<crate::types::BridgePersonSource>,
}

/// The source menus of the name, the bio and the links of a person's editor,
/// for the library language it shows.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonSourceMenus {
    pub name: BridgeFieldMenu,
    pub bio: BridgeFieldMenu,
    pub links: BridgeFieldMenu,
}

impl BridgeFieldValue {
    fn from_core(value: bae_app::FieldValue) -> Self {
        match value {
            bae_app::FieldValue::Text(text) => Self::Text { text },
            bae_app::FieldValue::Links(urls) => Self::Links { urls },
        }
    }
}

impl BridgeFieldMenu {
    fn from_core(menu: bae_app::FieldMenu) -> Self {
        use bae_app::MenuState;
        Self {
            rows: menu
                .rows
                .into_iter()
                .map(|row| BridgeMenuRow {
                    source: crate::types::BridgePersonSource::from_core(row.source),
                    state: match row.state {
                        MenuState::Asking => BridgeMenuRowState::Asking,
                        MenuState::Gives(value) => {
                            BridgeMenuRowState::Gives { value: BridgeFieldValue::from_core(value) }
                        }
                        MenuState::Nothing => BridgeMenuRowState::Nothing,
                        MenuState::NeedsKey => BridgeMenuRowState::NeedsKey,
                    },
                })
                .collect(),
            unreachable: menu
                .unreachable
                .into_iter()
                .map(crate::types::BridgePersonSource::from_core)
                .collect(),
        }
    }
}

impl BridgePersonSourceMenus {
    pub(crate) fn from_core(menus: bae_app::SourceMenus) -> Self {
        Self {
            name: BridgeFieldMenu::from_core(menus.name),
            bio: BridgeFieldMenu::from_core(menus.bio),
            links: BridgeFieldMenu::from_core(menus.links),
        }
    }
}

/// Where one source's pictures stand.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePictureSectionState {
    Asking,
    /// The addresses of the source's pictures in its order, which a Keep
    /// copies and the source picture's bytes are fetched by.
    Pictures {
        urls: Vec<String>,
        /// How many pictures the source shows, which its section's heading
        /// counts.
        count: u32,
    },
    /// The source is Discogs, which is not asked without a stored key.
    NeedsKey,
}

/// The section of the pictures screen for a source that gives pictures.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePictureSection {
    pub source: BridgeFetchedSource,
    pub state: BridgePictureSectionState,
}

/// The sections of the pictures screen after the kept pictures, in the order
/// sources show, and the sources that could not be reached, which the screen
/// names in one line ("bae can't reach Wikimedia Commons or Discogs offline,
/// so only kept pictures show.") and gives no section.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonSourcePictures {
    pub sections: Vec<BridgePictureSection>,
    pub unreachable: Vec<BridgeFetchedSource>,
}

impl BridgePersonSourcePictures {
    pub(crate) fn from_core(pictures: bae_app::SourcePictureSections) -> Self {
        use bae_app::PicturesState;
        Self {
            sections: pictures
                .sections
                .into_iter()
                .map(|section| BridgePictureSection {
                    source: BridgeFetchedSource::from_core(section.source),
                    state: match section.state {
                        PicturesState::Asking => BridgePictureSectionState::Asking,
                        PicturesState::NeedsKey => BridgePictureSectionState::NeedsKey,
                        PicturesState::Pictures(urls) => BridgePictureSectionState::Pictures {
                            count: u32::try_from(urls.len())
                                .expect("a source shows fewer than 2^32 pictures"),
                            urls,
                        },
                    },
                })
                .collect(),
            unreachable: pictures
                .unreachable
                .into_iter()
                .map(BridgeFetchedSource::from_core)
                .collect(),
        }
    }
}

/// What kind of artist MusicBrainz says one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMbArtistKind {
    Person,
    Group,
    Orchestra,
    Character,
    Choir,
    Other,
}
mirror_enum! { BridgeMbArtistKind = bae_catalogs::musicbrainz::MbArtistKind,
    from_core: pub(crate) fn,
    variants: { Person, Group, Orchestra, Character, Choir, Other },
}

/// What a catalog says of an artist its search found: each catalog says its
/// own things.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalogSays {
    MusicBrainz {
        disambiguation: Option<String>,
        kind: Option<BridgeMbArtistKind>,
        country: Option<String>,
        /// When the artist began or was born, as MusicBrainz writes the date.
        begin: Option<String>,
        end: Option<String>,
    },
    Discogs {
        thumbnail: Option<String>,
    },
}

/// An artist a catalog's search found.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCatalogArtistMatch {
    pub record_id: String,
    pub name: String,
    pub says: BridgeCatalogSays,
}

impl BridgeCatalogArtistMatch {
    pub(crate) fn from_core(found: bae_catalogs::artist_search::CatalogArtistMatch) -> Self {
        use bae_catalogs::artist_search::CatalogSays;
        Self {
            record_id: found.record_id,
            name: found.name,
            says: match found.says {
                CatalogSays::MusicBrainz { disambiguation, kind, country, begin, end } => {
                    BridgeCatalogSays::MusicBrainz {
                        disambiguation,
                        kind: kind.map(BridgeMbArtistKind::from_core),
                        country,
                        begin,
                        end,
                    }
                }
                CatalogSays::Discogs { thumbnail } => BridgeCatalogSays::Discogs { thumbnail },
            },
        }
    }
}

impl From<bae_app::PersonCatalogError> for crate::types::BridgeError {
    fn from(error: bae_app::PersonCatalogError) -> Self {
        crate::types::BridgeError::categorized(error.category(), error)
    }
}

/// Whether the library keeps a copy of each of a list of source pictures for
/// a person, as live as the person's kept pictures.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeKeptSourcePictures {
    /// For each asked address in order, whether a kept picture copies it,
    /// which the picture shows as *Kept*, off.
    pub kept: Vec<bool>,
}

/// Where a search of a catalog's artists stands.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalogSearchState {
    Searching,
    /// The artists the catalog lists, best match first.
    Found {
        matches: Vec<BridgeCatalogArtistMatch>,
    },
    /// The catalog is Discogs, which cannot be searched without a stored key.
    NeedsKey,
    /// The catalog could not be reached.
    Unreachable,
}

impl BridgeCatalogSearchState {
    pub(crate) fn from_core(state: bae_catalogs::artist_search::CatalogSearchState) -> Self {
        use bae_catalogs::artist_search::CatalogSearchState as State;
        match state {
            State::Searching => Self::Searching,
            State::Found(found) => Self::Found {
                matches: found.into_iter().map(BridgeCatalogArtistMatch::from_core).collect(),
            },
            State::NeedsKey => Self::NeedsKey,
            State::Unreachable => Self::Unreachable,
        }
    }
}
