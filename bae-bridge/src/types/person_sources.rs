//! What the sources a person's linked records lead to say of them, and the
//! artists a catalog lists under a name.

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

/// A bio a source has, in one language.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourceBio {
    /// A language tag in its canonical form.
    pub language: String,
    pub text: String,
}

/// An address a source gives for a person.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourceLink {
    /// The language the link is for; none for a link in every language.
    pub language: Option<String>,
    pub url: String,
}

/// What a source says of a person, by field. A field the source has nothing
/// for is none or empty.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourceValues {
    pub name: Option<String>,
    pub bios: Vec<BridgeSourceBio>,
    pub links: Vec<BridgeSourceLink>,
    pub other_names: Vec<String>,
}

/// Where one source's answer stands.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSourceState {
    Asking,
    Answered {
        values: BridgeSourceValues,
    },
    /// The person links a Discogs record, which cannot be asked without a
    /// stored key.
    NeedsKey,
    /// The source could not be reached, or answered with an error.
    Unreachable,
}

/// A source and where its answer stands.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourceEntry {
    pub source: BridgeFetchedSource,
    pub state: BridgeSourceState,
}

/// The source the links a person has in one language came from.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLinksSource {
    pub language: String,
    pub source: BridgeFetchedSource,
}

/// Every source asked for a person, in the order sources show; none when the
/// person links no record.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonSources {
    pub sources: Vec<BridgeSourceEntry>,
    /// The source the name the person has came from: the first answer that
    /// gives that name; none while no answer does.
    pub name_source: Option<BridgeFetchedSource>,
    /// For each language the person has links in, the source those links came
    /// from: the first answer that gives exactly them; a language no answer
    /// gives them for has none.
    pub links_sources: Vec<BridgeLinksSource>,
}

impl BridgePersonSources {
    pub(crate) fn from_core(snapshot: bae_catalogs::person_sources::SourcesSnapshot) -> Self {
        use bae_catalogs::person_sources::SourceState;
        let name_source = snapshot.name_source().map(BridgeFetchedSource::from_core);
        let links_sources = snapshot
            .link_languages()
            .filter_map(|language| {
                snapshot.links_source(language).map(|source| BridgeLinksSource {
                    language: language.to_string(),
                    source: BridgeFetchedSource::from_core(source),
                })
            })
            .collect();
        Self {
            name_source,
            links_sources,
            sources: snapshot
                .sources
                .into_iter()
                .map(|(source, state)| BridgeSourceEntry {
                    source: BridgeFetchedSource::from_core(source),
                    state: match state {
                        SourceState::Asking => BridgeSourceState::Asking,
                        SourceState::NeedsKey => BridgeSourceState::NeedsKey,
                        SourceState::Unreachable => BridgeSourceState::Unreachable,
                        SourceState::Answered(values) => BridgeSourceState::Answered {
                            values: BridgeSourceValues {
                                name: values.name,
                                bios: values
                                    .bios
                                    .into_iter()
                                    .map(|(language, text)| BridgeSourceBio { language, text })
                                    .collect(),
                                links: values
                                    .links
                                    .into_iter()
                                    .map(|link| BridgeSourceLink {
                                        language: link.language,
                                        url: link.url,
                                    })
                                    .collect(),
                                other_names: values.other_names,
                            },
                        },
                    },
                })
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

/// A picture a source shows of a person.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourcePicture {
    pub url: String,
    /// Whether the library keeps a copy of it for the person, which the
    /// picture shows as *Kept*, off.
    pub kept: bool,
}

/// Where one source's pictures stand.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSourcePicturesState {
    Asking,
    Answered {
        pictures: Vec<BridgeSourcePicture>,
        /// How many pictures the source shows, which its section's heading
        /// counts.
        count: u32,
    },
    NeedsKey,
    Unreachable,
}

/// A source and where its pictures stand.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourcePicturesEntry {
    pub source: BridgeFetchedSource,
    pub state: BridgeSourcePicturesState,
}

/// The pictures every source asked for a person shows, in the order sources
/// show, as sources answer and as the person keeps pictures.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonSourcePictures {
    pub sources: Vec<BridgeSourcePicturesEntry>,
}

impl BridgePersonSourcePictures {
    pub(crate) fn from_core(pictures: bae_app::PersonSourcePictures) -> Self {
        use bae_app::SourcePicturesState as State;
        Self {
            sources: pictures
                .sources
                .into_iter()
                .map(|(source, state)| BridgeSourcePicturesEntry {
                    source: BridgeFetchedSource::from_core(source),
                    state: match state {
                        State::Asking => BridgeSourcePicturesState::Asking,
                        State::NeedsKey => BridgeSourcePicturesState::NeedsKey,
                        State::Unreachable => BridgeSourcePicturesState::Unreachable,
                        State::Answered(pictures) => BridgeSourcePicturesState::Answered {
                            count: u32::try_from(pictures.len())
                                .expect("a source shows fewer than 2^32 pictures"),
                            pictures: pictures
                                .into_iter()
                                .map(|picture| BridgeSourcePicture {
                                    url: picture.url,
                                    kept: picture.kept,
                                })
                                .collect(),
                        },
                    },
                })
                .collect(),
        }
    }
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
