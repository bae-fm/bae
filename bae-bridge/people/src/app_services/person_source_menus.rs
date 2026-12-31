//! What each linked source gives a person's editor, as the editor's screens
//! draw it (§2.3, "Editing a person" and "A person's pictures"): each field's
//! menu rows for the library language the editor shows, each source's
//! pictures, the one line that names every source that could not be reached,
//! and that a person who links no record has no source.

use bae_catalogs::person_sources::{FetchedSource, SourceState, SourcesSnapshot};
use bae_records::PersonSource;

/// Where one source's answer for a field stands, `V` being what the field
/// takes: the name's or the bio's text, or the links' addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuState<V> {
    Asking,
    /// The value the source gives the field.
    Gives(V),
    /// The source answered with nothing for the field.
    Nothing,
    /// The source is Discogs, which is not asked without a stored key.
    NeedsKey,
}

/// One row of a field's menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRow<V> {
    /// The source a pick of the row stores for the field.
    pub source: PersonSource,
    pub state: MenuState<V>,
}

/// A field's menu: a row for each source of the field that can be asked, those
/// of them that cannot be reached, which the menu names in one line (none when every source
/// can be reached), whether a busy MusicBrainz keeps the rows asking, and the
/// page its Discogs data notice opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldMenu<V> {
    pub rows: Vec<MenuRow<V>>,
    pub unreachable: Option<Vec<PersonSource>>,
    /// Whether MusicBrainz turns everyone away and keeps the ask waiting.
    pub musicbrainz_busy: bool,
    /// The page of the Discogs record the person links, when a row shows a
    /// value from Discogs.
    pub discogs_page: Option<url::Url>,
}

/// What the source menus of a person's editor list, for one library
/// language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceMenus {
    /// The person links no record, so no source is asked and each field's
    /// menu says so.
    NoLinkedRecord,
    /// The menus of a person who links a record.
    Linked(LinkedSourceMenus),
}

/// The menus of the name, the bio and the links: the name and the bio take
/// text, the links take the links' addresses in the order the source gives
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedSourceMenus {
    pub name: FieldMenu<String>,
    pub bio: FieldMenu<String>,
    pub links: FieldMenu<Vec<String>>,
}

/// The source a pick of a fetched source stores; Wikimedia Commons gives
/// pictures only, so it has none.
fn stored_source(source: FetchedSource) -> Option<PersonSource> {
    match source {
        FetchedSource::MusicBrainz => Some(PersonSource::MusicBrainz),
        FetchedSource::Discogs => Some(PersonSource::Discogs),
        FetchedSource::Wikipedia => Some(PersonSource::Wikipedia),
        FetchedSource::Commons => None,
    }
}

/// The sources that give a name and links.
const NAME_AND_LINKS_SOURCES: &[PersonSource] =
    &[PersonSource::MusicBrainz, PersonSource::Discogs, PersonSource::Wikipedia];

/// The sources that give a bio.
const BIO_SOURCES: &[PersonSource] = &[PersonSource::Discogs, PersonSource::Wikipedia];

/// The menu of one field: the value each of the field's `sources` gives for
/// it, as `value` reads it from what the source answered.
fn menu<V>(
    snapshot: &SourcesSnapshot,
    sources: &[PersonSource],
    discogs_page: Option<&url::Url>,
    value: impl Fn(&bae_catalogs::person_sources::SourceValues) -> Option<V>,
) -> FieldMenu<V> {
    let mut rows = Vec::new();
    let mut unreachable = Vec::new();
    for (fetched, state) in &snapshot.sources {
        let Some(source) = stored_source(*fetched) else { continue };
        if !sources.contains(&source) {
            continue;
        }
        let state = match state {
            SourceState::Asking => MenuState::Asking,
            SourceState::NeedsKey => MenuState::NeedsKey,
            SourceState::Unreachable(_) => {
                unreachable.push(source);
                continue;
            }
            SourceState::Answered(values) => match value(values) {
                Some(value) => MenuState::Gives(value),
                None => MenuState::Nothing,
            },
            // The mirror picked has no record to take a value from.
            SourceState::NotInMirror => MenuState::Nothing,
        };
        rows.push(MenuRow { source, state });
    }
    let lists_discogs = rows
        .iter()
        .any(|row| row.source == PersonSource::Discogs && matches!(row.state, MenuState::Gives(_)));
    FieldMenu {
        rows,
        unreachable: (!unreachable.is_empty()).then_some(unreachable),
        musicbrainz_busy: snapshot.musicbrainz_busy,
        discogs_page: discogs_page.filter(|_| lists_discogs).cloned(),
    }
}

impl SourceMenus {
    /// The menus `snapshot` gives for the library language `language`, a
    /// canonical tag. `discogs_page` is the page of the Discogs record the
    /// person links, none when they link none.
    pub fn of(snapshot: &SourcesSnapshot, language: &str, discogs_page: Option<&url::Url>) -> Self {
        // The ask lists no source exactly when the person links no record. A
        // source that can't be reached is listed, and its menus have no row.
        if snapshot.sources.is_empty() {
            return Self::NoLinkedRecord;
        }
        Self::Linked(LinkedSourceMenus {
            name: menu(snapshot, NAME_AND_LINKS_SOURCES, discogs_page, |values| {
                values.name.clone()
            }),
            bio: menu(snapshot, BIO_SOURCES, discogs_page, |values| {
                values.bios.get(language).cloned()
            }),
            links: menu(snapshot, NAME_AND_LINKS_SOURCES, discogs_page, |values| {
                let links: Vec<String> = values
                    .links
                    .iter()
                    .filter(|link| link.language.as_deref().is_none_or(|own| own == language))
                    .map(|link| link.url.clone())
                    .collect();
                (!links.is_empty()).then_some(links)
            }),
        })
    }
}

#[cfg(test)]
impl SourceMenus {
    /// The menus of a person who links a record.
    pub(crate) fn linked(self) -> LinkedSourceMenus {
        match self {
            Self::Linked(menus) => menus,
            Self::NoLinkedRecord => panic!("the person links a record"),
        }
    }
}

/// Where one source's pictures stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PicturesState {
    /// The source's pictures.
    Pictures {
        /// The pictures, in the source's order.
        pictures: Vec<SourcePicture>,
        /// The page of the Discogs record the person links, when the source
        /// is Discogs.
        discogs_page: Option<url::Url>,
    },
    NeedsKey,
}

/// A picture a source shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePicture {
    /// The picture's address, which a Keep copies and its bytes are fetched
    /// by.
    pub url: String,
    /// Whether a picture kept for the person copies it.
    pub kept: bool,
}

/// A source's section of the pictures screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureSection {
    pub source: FetchedSource,
    pub state: PicturesState,
}

/// What the screen's line says while sources are still asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskingSources {
    /// The sources still asked, which the line names.
    Named(Vec<FetchedSource>),
    /// A busy MusicBrainz keeps them waiting, which the line says instead.
    MusicBrainzBusy,
}

/// The pictures every source that gives pictures shows, the sources still
/// asked, which the screen says in one line while they ask, and the sources
/// that could not be reached, which it names in one line; each is none when
/// no source is in that state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePictureSections {
    pub sections: Vec<PictureSection>,
    pub asking: Option<AskingSources>,
    pub unreachable: Option<Vec<FetchedSource>>,
}

impl SourcePictureSections {
    /// The addresses of the pictures `snapshot` shows of `browsed`, the
    /// sources whose pictures the screen lists, in the order of its sections.
    pub fn addresses(browsed: &[FetchedSource], snapshot: &SourcesSnapshot) -> Vec<String> {
        Self::picture_sources(browsed, snapshot)
            .flat_map(|(_, state)| match state {
                SourceState::Answered(values) => values.pictures.clone(),
                SourceState::Asking
                | SourceState::NeedsKey
                | SourceState::Unreachable(_)
                | SourceState::NotInMirror => Vec::new(),
            })
            .collect()
    }

    /// The sections `snapshot` gives of `browsed`, the sources whose pictures
    /// the screen lists
    /// ([`bae_catalogs::providers::CatalogSession::browsed_picture_sources`]):
    /// each when it needs the key or when it shows a picture. A source still
    /// asked, one that can't be reached and one that answered with none have
    /// no section, and a source outside `browsed` is named nowhere. `kept` is
    /// the library's answer for the addresses [`Self::addresses`] gives of
    /// `browsed` and `snapshot`, one row for each picture in the same order,
    /// with whether a picture kept for the person copies it. `discogs_page` is
    /// the page of the Discogs record the person links, none when they link
    /// none.
    pub fn of(
        browsed: &[FetchedSource],
        snapshot: &SourcesSnapshot,
        kept: &[(String, bool)],
        discogs_page: Option<&url::Url>,
    ) -> Self {
        let mut sections = Vec::new();
        let mut asking = Vec::new();
        let mut unreachable = Vec::new();
        let mut rows = kept.iter();
        for (source, state) in Self::picture_sources(browsed, snapshot) {
            let state = match state {
                SourceState::Asking => {
                    asking.push(*source);
                    continue;
                }
                SourceState::NeedsKey => PicturesState::NeedsKey,
                SourceState::Unreachable(_) => {
                    unreachable.push(*source);
                    continue;
                }
                SourceState::NotInMirror => continue,
                SourceState::Answered(values) if values.pictures.is_empty() => continue,
                SourceState::Answered(values) => PicturesState::Pictures {
                    pictures: rows
                        .by_ref()
                        .take(values.pictures.len())
                        .map(|(url, kept)| SourcePicture { url: url.clone(), kept: *kept })
                        .collect(),
                    discogs_page: discogs_page
                        .filter(|_| *source == FetchedSource::Discogs)
                        .cloned(),
                },
            };
            sections.push(PictureSection { source: *source, state });
        }
        Self {
            sections,
            asking: (!asking.is_empty()).then_some(if snapshot.musicbrainz_busy {
                AskingSources::MusicBrainzBusy
            } else {
                AskingSources::Named(asking)
            }),
            unreachable: (!unreachable.is_empty()).then_some(unreachable),
        }
    }

    /// The sources of `browsed` that `snapshot` holds, in the order of
    /// `browsed`.
    pub(super) fn picture_sources<'a>(
        browsed: &'a [FetchedSource],
        snapshot: &'a SourcesSnapshot,
    ) -> impl Iterator<Item = &'a (FetchedSource, SourceState)> {
        browsed.iter().filter_map(|picture_source| {
            snapshot.sources.iter().find(|(source, _)| source == picture_source)
        })
    }
}

#[cfg(test)]
#[path = "person_source_menus_tests.rs"]
mod tests;
