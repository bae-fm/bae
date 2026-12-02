//! What each linked source gives a person's editor, as the editor's screens
//! draw it (§2.3, "Editing a person" and "A person's pictures"): each field's
//! menu rows for the library language the editor shows, each source's
//! pictures, and the one line that names every source that could not be
//! reached.

use bae_catalogs::person_sources::{FetchedSource, SourceState, SourcesSnapshot};
use bae_records::PersonSource;

/// What a source gives for a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    /// The name, or the bio in the shown language.
    Text(String),
    /// The links for the shown language, in the order the source gives them.
    Links(Vec<String>),
}

/// Where one source's answer for a field stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuState {
    Asking,
    Gives(FieldValue),
    /// The source answered with nothing for the field.
    Nothing,
    /// The source is Discogs, which is not asked without a stored key.
    NeedsKey,
}

/// One row of a field's menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRow {
    /// The source a pick of the row stores for the field.
    pub source: PersonSource,
    pub state: MenuState,
}

/// A field's menu: a row for each source that can be asked, and the sources
/// that cannot be reached, which the menu names in one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldMenu {
    pub rows: Vec<MenuRow>,
    pub unreachable: Vec<PersonSource>,
}

/// The menus of the name, the bio and the links, for one library language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMenus {
    pub name: FieldMenu,
    pub bio: FieldMenu,
    pub links: FieldMenu,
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

impl SourceMenus {
    /// The menus `snapshot` gives for the library language `language`, a
    /// canonical tag.
    pub fn of(snapshot: &SourcesSnapshot, language: &str) -> Self {
        let menu =
            |value: fn(&bae_catalogs::person_sources::SourceValues, &str) -> Option<FieldValue>| {
                let mut menu = FieldMenu { rows: Vec::new(), unreachable: Vec::new() };
                for (fetched, state) in &snapshot.sources {
                    let Some(source) = stored_source(*fetched) else { continue };
                    let state = match state {
                        SourceState::Asking => MenuState::Asking,
                        SourceState::NeedsKey => MenuState::NeedsKey,
                        SourceState::Unreachable => {
                            menu.unreachable.push(source);
                            continue;
                        }
                        SourceState::Answered(values) => match value(values, language) {
                            Some(value) => MenuState::Gives(value),
                            None => MenuState::Nothing,
                        },
                    };
                    menu.rows.push(MenuRow { source, state });
                }
                menu
            };
        Self {
            name: menu(|values, _| {
                values.name.clone().filter(|name| !name.trim().is_empty()).map(FieldValue::Text)
            }),
            bio: menu(|values, language| {
                values
                    .bios
                    .get(language)
                    .filter(|bio| !bio.trim().is_empty())
                    .cloned()
                    .map(FieldValue::Text)
            }),
            links: menu(|values, language| {
                let links: Vec<String> = values
                    .links
                    .iter()
                    .filter(|link| link.language.as_deref().is_none_or(|own| own == language))
                    .map(|link| link.url.clone())
                    .collect();
                (!links.is_empty()).then_some(FieldValue::Links(links))
            }),
        }
    }
}

/// Where one source's pictures stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PicturesState {
    Asking,
    /// The addresses of the pictures the source shows, in its order.
    Pictures(Vec<String>),
    NeedsKey,
}

/// A source's section of the pictures screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureSection {
    pub source: FetchedSource,
    pub state: PicturesState,
}

/// The pictures every source that gives pictures shows, and the sources that
/// could not be reached, which the screen names in one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePictureSections {
    pub sections: Vec<PictureSection>,
    pub unreachable: Vec<FetchedSource>,
}

impl SourcePictureSections {
    /// The sections `snapshot` gives: Discogs and Wikimedia Commons, which
    /// are the sources with pictures, each while it asks, when it needs the
    /// key, or when it shows a picture; a source that answered with none has
    /// no section.
    pub fn of(snapshot: &SourcesSnapshot) -> Self {
        let mut sections = Vec::new();
        let mut unreachable = Vec::new();
        for (source, state) in &snapshot.sources {
            if !matches!(source, FetchedSource::Discogs | FetchedSource::Commons) {
                continue;
            }
            let state = match state {
                SourceState::Asking => PicturesState::Asking,
                SourceState::NeedsKey => PicturesState::NeedsKey,
                SourceState::Unreachable => {
                    unreachable.push(*source);
                    continue;
                }
                SourceState::Answered(values) if values.pictures.is_empty() => continue,
                SourceState::Answered(values) => PicturesState::Pictures(values.pictures.clone()),
            };
            sections.push(PictureSection { source: *source, state });
        }
        Self { sections, unreachable }
    }
}

#[cfg(test)]
#[path = "person_source_menus_tests.rs"]
mod tests;
