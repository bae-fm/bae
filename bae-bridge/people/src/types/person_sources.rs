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

/// The types of one field's source menu, for a field that takes `$value`.
macro_rules! field_menu_types {
    ($menu:ident, $row:ident, $state:ident, $value:ty) => {
        /// Where one source's answer for a field stands.
        #[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
        pub enum $state {
            Asking,
            /// The source's value for the field, which a pick fills the field
            /// with.
            Gives {
                value: $value,
            },
            /// The source answered with nothing for the field, which its row
            /// shows as none.
            Nothing,
            /// The source is Discogs, which is not asked without a stored key.
            NeedsKey,
        }

        /// One row of a field's source menu.
        #[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
        pub struct $row {
            /// The source a pick of the row stores for the field.
            pub source: crate::types::BridgePersonSource,
            pub state: $state,
        }

        /// A field's source menu: a row for each source that can be asked, in
        /// the order sources show, whether a busy MusicBrainz keeps the rows
        /// asking, and the sources that could not be reached,
        /// which the menu names in one line ("bae can't reach Wikipedia or
        /// Discogs offline, so the bio stays as it is.") and gives no row; none
        /// while every source can be reached. `discogs_page` is the page the
        /// Discogs data notice at the menu's end opens, none while no row
        /// shows a value from Discogs.
        #[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
        pub struct $menu {
            pub rows: Vec<$row>,
            pub unreachable: Option<Vec<crate::types::BridgePersonSource>>,
            /// Whether MusicBrainz turns everyone away and keeps the ask
            /// waiting, which the menu says.
            pub musicbrainz_busy: bool,
            pub discogs_page: Option<url::Url>,
        }

        impl $menu {
            fn from_core(menu: crate::FieldMenu<$value>) -> Self {
                use crate::MenuState;
                Self {
                    rows: menu
                        .rows
                        .into_iter()
                        .map(|row| $row {
                            source: crate::types::BridgePersonSource::from_core(row.source),
                            state: match row.state {
                                MenuState::Asking => $state::Asking,
                                MenuState::Gives(value) => $state::Gives { value },
                                MenuState::Nothing => $state::Nothing,
                                MenuState::NeedsKey => $state::NeedsKey,
                            },
                        })
                        .collect(),
                    unreachable: menu.unreachable.map(|sources| {
                        sources
                            .into_iter()
                            .map(crate::types::BridgePersonSource::from_core)
                            .collect()
                    }),
                    musicbrainz_busy: menu.musicbrainz_busy,
                    discogs_page: menu.discogs_page,
                }
            }
        }
    };
}

// The menus of the name and the bio, which take text.
field_menu_types!(BridgeTextMenu, BridgeTextMenuRow, BridgeTextRowState, String);
// The menu of the links, which takes the addresses in the order the source gives them.
field_menu_types!(BridgeLinksMenu, BridgeLinksMenuRow, BridgeLinksRowState, Vec<String>);

/// What the source menus of a person's editor list, for the library language
/// it shows.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonSourceMenus {
    /// The person links no record, so no source is asked: each field's menu
    /// says "No linked record" in one line.
    NoLinkedRecord,
    /// The menus of a person who links a record.
    Linked { menus: BridgeLinkedSourceMenus },
}

/// The source menus of the name, the bio and the links of a person who links
/// a record.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLinkedSourceMenus {
    pub name: BridgeTextMenu,
    pub bio: BridgeTextMenu,
    pub links: BridgeLinksMenu,
}

impl BridgePersonSourceMenus {
    pub(crate) fn from_core(menus: crate::SourceMenus) -> Self {
        match menus {
            crate::SourceMenus::NoLinkedRecord => Self::NoLinkedRecord,
            crate::SourceMenus::Linked(menus) => Self::Linked {
                menus: BridgeLinkedSourceMenus {
                    name: BridgeTextMenu::from_core(menus.name),
                    bio: BridgeTextMenu::from_core(menus.bio),
                    links: BridgeLinksMenu::from_core(menus.links),
                },
            },
        }
    }
}

/// Where one source's pictures stand.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePictureSectionState {
    /// The source's pictures in its order.
    Pictures {
        pictures: Vec<BridgeSourcePicture>,
        /// How many pictures the source shows, which its section's heading
        /// counts.
        count: u32,
        /// The page of the Discogs record the person links, which the
        /// section's data notice opens; none for every other source.
        discogs_page: Option<url::Url>,
    },
    /// The source is Discogs, which is not asked without a stored key.
    NeedsKey,
}

/// A picture a source shows.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourcePicture {
    /// The picture's address, which a Keep copies and its bytes are fetched
    /// by.
    pub url: String,
    /// Whether a picture kept for the person copies it, which the picture
    /// shows as *Kept*.
    pub kept: bool,
}

/// The section of the pictures screen for a source that gives pictures.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePictureSection {
    pub source: BridgeFetchedSource,
    pub state: BridgePictureSectionState,
}

/// What the pictures screen's line says while sources are still asked.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAskingSources {
    /// The sources still asked, which the line names.
    Named { sources: Vec<BridgeFetchedSource> },
    /// A busy MusicBrainz keeps them waiting, which the line says instead.
    MusicBrainzBusy,
}

impl BridgeAskingSources {
    fn from_core(asking: crate::AskingSources) -> Self {
        use crate::AskingSources as A;
        match asking {
            A::Named(sources) => Self::Named {
                sources: sources.into_iter().map(BridgeFetchedSource::from_core).collect(),
            },
            A::MusicBrainzBusy => Self::MusicBrainzBusy,
        }
    }
}

/// The sections of the pictures screen after the kept pictures, in the order
/// sources show, the sources still asked, and the sources that could not be
/// reached. A source still asked or out of reach has no section: the screen
/// names each group in one line ("bae can't reach Wikimedia Commons or
/// Discogs offline, so only kept pictures show.").
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonSourcePictures {
    pub sections: Vec<BridgePictureSection>,
    /// The line for the sources still asked; none when every source has
    /// answered.
    pub asking: Option<BridgeAskingSources>,
    /// None while every source can be reached.
    pub unreachable: Option<Vec<BridgeFetchedSource>>,
}

impl BridgePersonSourcePictures {
    pub(crate) fn from_core(pictures: crate::SourcePictureSections) -> Self {
        use crate::PicturesState;
        Self {
            sections: pictures
                .sections
                .into_iter()
                .map(|section| BridgePictureSection {
                    source: BridgeFetchedSource::from_core(section.source),
                    state: match section.state {
                        PicturesState::NeedsKey => BridgePictureSectionState::NeedsKey,
                        PicturesState::Pictures { pictures, discogs_page } => {
                            BridgePictureSectionState::Pictures {
                                discogs_page,
                                count: u32::try_from(pictures.len())
                                    .expect("a source shows fewer than 2^32 pictures"),
                                pictures: pictures
                                    .into_iter()
                                    .map(|picture| BridgeSourcePicture {
                                        url: picture.url,
                                        kept: picture.kept,
                                    })
                                    .collect(),
                            }
                        }
                    },
                })
                .collect(),
            asking: pictures.asking.map(BridgeAskingSources::from_core),
            unreachable: pictures
                .unreachable
                .map(|sources| sources.into_iter().map(BridgeFetchedSource::from_core).collect()),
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

impl BridgeCatalogSays {
    pub(crate) fn from_core(says: bae_catalogs::artist_search::CatalogSays) -> Self {
        use bae_catalogs::artist_search::CatalogSays;
        match says {
            CatalogSays::MusicBrainz(says) => Self::of_musicbrainz(says),
            CatalogSays::Discogs { thumbnail } => Self::Discogs { thumbnail },
        }
    }

    /// What MusicBrainz says of an artist in its short fields.
    pub(crate) fn of_musicbrainz(says: bae_catalogs::musicbrainz::MbArtistSays) -> Self {
        let bae_catalogs::musicbrainz::MbArtistSays { disambiguation, kind, country, begin, end } =
            says;
        Self::MusicBrainz {
            disambiguation,
            kind: kind.map(BridgeMbArtistKind::from_core),
            country,
            begin,
            end,
        }
    }
}

impl BridgeCatalogArtistMatch {
    pub(crate) fn from_core(found: bae_catalogs::artist_search::CatalogArtistMatch) -> Self {
        Self {
            record_id: found.record_id,
            name: found.name,
            says: BridgeCatalogSays::from_core(found.says),
        }
    }
}

/// A person a catalog found for the name typed into an artist picker.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCatalogPerson {
    pub found: BridgeCatalogArtistMatch,
    /// The credit picking the person makes: a new person by the catalog's
    /// name for them, linked to their record.
    pub credit: bae_bridge_shared::BridgeArtistCredit,
}

/// Where the catalogs' search for the name typed into an artist picker
/// stands.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalogPeopleState {
    /// A catalog has not answered; `musicbrainz_busy` while MusicBrainz keeps
    /// the search waiting by turning everyone away.
    Searching { musicbrainz_busy: bool },
    /// The people the catalogs that answered found that the library doesn't
    /// hold, MusicBrainz's first, and the catalogs bae could not reach, when
    /// there are any.
    Answered {
        people: Vec<BridgeCatalogPerson>,
        unreachable: Option<Vec<bae_bridge_shared::BridgeLookupCatalog>>,
        /// The page of Discogs' search for the typed name, which the data
        /// notice under the people opens; none when none of them is Discogs'.
        discogs_page: Option<url::Url>,
    },
}

impl BridgeCatalogPeopleState {
    pub(crate) fn from_core(state: bae_catalogs::artist_search::CatalogPeopleState) -> Self {
        use bae_catalogs::artist_search::CatalogPeopleState as State;
        match state {
            State::Searching { musicbrainz_busy } => Self::Searching { musicbrainz_busy },
            State::Answered { people, unreachable, discogs_page } => Self::Answered {
                discogs_page,
                people: people
                    .into_iter()
                    .map(|person| BridgeCatalogPerson {
                        credit: bae_bridge_shared::BridgeArtistCredit::from_core(person.credit()),
                        found: BridgeCatalogArtistMatch::from_core(person.found),
                    })
                    .collect(),
                unreachable: (!unreachable.is_empty()).then(|| {
                    unreachable
                        .into_iter()
                        .map(bae_bridge_shared::BridgeLookupCatalog::from_core)
                        .collect()
                }),
            },
        }
    }
}

impl From<crate::PersonCatalogError> for bae_bridge_shared::BridgeError {
    fn from(error: crate::PersonCatalogError) -> Self {
        bae_bridge_shared::BridgeError::categorized(error.category(), &error)
    }
}

/// Where a search of a catalog's artists stands.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalogSearchState {
    /// The search has not answered; `musicbrainz_busy` while MusicBrainz keeps
    /// it waiting by turning everyone away, which the sheet says.
    Searching { musicbrainz_busy: bool },
    /// The artists the catalog lists, best match first.
    Found {
        matches: Vec<BridgeCatalogArtistMatch>,
        /// The record a picker selects before the person picks one: the best
        /// match's, and none when the catalog lists no artist.
        selected_record_id: Option<String>,
        /// The page of Discogs' search for the name, which the data notice
        /// under the matches opens; none for another catalog and when no
        /// artist is listed.
        discogs_page: Option<url::Url>,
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
            State::Searching { musicbrainz_busy } => Self::Searching { musicbrainz_busy },
            State::Found { matches, selected_record_id, discogs_page } => Self::Found {
                matches: matches.into_iter().map(BridgeCatalogArtistMatch::from_core).collect(),
                selected_record_id,
                discogs_page,
            },
            State::NeedsKey => Self::NeedsKey,
            State::Unreachable => Self::Unreachable,
        }
    }
}
