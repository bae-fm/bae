//! A person's bio and links in each library language, and the edit that
//! changes them with the person's names.

use crate::BridgeError;
use std::collections::HashMap;

/// A source a bio comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonSource {
    Wikipedia,
    Discogs,
    MusicBrainz,
}
mirror_enum! { BridgePersonSource = bae_records::PersonSource,
    from_core: pub(crate) fn, into_core: pub(crate) fn,
    variants: { Wikipedia, Discogs, MusicBrainz },
}

/// A bio and the source it came from.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonBio {
    pub text: String,
    pub source: BridgePersonSource,
}

/// The site a link goes to.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLinkSite {
    Wikipedia,
    Wikidata,
    Discogs,
    MusicBrainz,
    AllMusic,
    Bandcamp,
    YouTube,
    Instagram,
    SoundCloud,
    Facebook,
    /// Any other address.
    Website,
}

impl BridgeLinkSite {
    fn from_core(site: bae_types::person_link::LinkSite) -> Self {
        use bae_types::person_link::LinkSite as S;
        match site {
            S::Wikipedia => Self::Wikipedia,
            S::Wikidata => Self::Wikidata,
            S::Discogs => Self::Discogs,
            S::MusicBrainz => Self::MusicBrainz,
            S::AllMusic => Self::AllMusic,
            S::Bandcamp => Self::Bandcamp,
            S::YouTube => Self::YouTube,
            S::Instagram => Self::Instagram,
            S::SoundCloud => Self::SoundCloud,
            S::Facebook => Self::Facebook,
            S::Website => Self::Website,
        }
    }
}

/// A web link on a person's page.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeWebLink {
    pub url: String,
    pub site: BridgeLinkSite,
    /// Whether the page opens the link at once. A link to another site asks
    /// "Open link?" first.
    pub opens_at_once: bool,
}

impl BridgeWebLink {
    fn from_core(link: bae_types::person_link::PersonLink) -> Self {
        Self {
            opens_at_once: link.site.opens_at_once(),
            site: BridgeLinkSite::from_core(link.site),
            url: link.url,
        }
    }
}

impl BridgePersonBio {
    fn from_core(bio: bae_records::PersonBio) -> Self {
        Self { text: bio.text, source: BridgePersonSource::from_core(bio.source) }
    }
}

/// What the person editor's text read is asked: the person, and the library
/// language its fields show, or none for the library's first.
#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct BridgePersonEditTextRequest {
    pub artist_id: String,
    pub language: Option<String>,
}

impl From<BridgePersonEditTextRequest> for bae_views::person_editor::PersonEditTextRequest {
    fn from(request: BridgePersonEditTextRequest) -> Self {
        Self { artist_id: request.artist_id, language: request.language }
    }
}

impl From<bae_views::person_editor::PersonEditTextRequest> for BridgePersonEditTextRequest {
    fn from(request: bae_views::person_editor::PersonEditTextRequest) -> Self {
        Self { artist_id: request.artist_id, language: request.language }
    }
}

/// The bio and links the editor's fields show, in one library language.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonEditText {
    /// The source the person picked the name from; none for a name any other
    /// write gave.
    pub name_source: Option<BridgePersonSource>,
    /// The source the person picked the language's links from; none for links
    /// any other write gave.
    pub links_source: Option<BridgePersonSource>,
    /// The library language the fields show: the one asked for while the
    /// library keeps it, else the library's first.
    pub language: String,
    pub bio: Option<BridgePersonBio>,
    /// In the order the person gave them.
    pub links: Vec<BridgeWebLink>,
    /// The library's languages in order, one marked as the language the
    /// fields show, for the editor's language control; none while the
    /// library has one language, which shows no control.
    pub languages: Option<Vec<BridgeEditLanguage>>,
}

/// A library language the editor's language control offers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeEditLanguage {
    /// The language tag, in its canonical form.
    pub tag: String,
    /// The language's name in its own language ("Svenska").
    pub name: String,
    /// Whether the editor's fields show this language.
    pub selected: bool,
}

impl BridgePersonEditText {
    pub(crate) fn from_core(edit: bae_views::person_editor::PersonEditText) -> Self {
        let bae_views::person_editor::PersonEditText { name_source, text, languages } = edit;
        Self {
            name_source: name_source.map(BridgePersonSource::from_core),
            links_source: text.links_source.map(BridgePersonSource::from_core),
            language: text.language,
            bio: text.bio.map(BridgePersonBio::from_core),
            links: text.links.into_iter().map(BridgeWebLink::from_core).collect(),
            languages: languages.map(|languages| {
                languages
                    .into_iter()
                    .map(|language| BridgeEditLanguage {
                        tag: language.language.tag,
                        name: language.language.name,
                        selected: language.selected,
                    })
                    .collect()
            }),
        }
    }
}

/// The bio and links a person's page shows, in the language it shows.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonShownText {
    /// None when the person keeps no bio in that language.
    pub bio: Option<BridgePersonBio>,
    /// None when the person keeps no link in that language.
    pub links: Option<Vec<BridgeWebLink>>,
}

impl BridgePersonShownText {
    pub(crate) fn from_core(text: bae_views::person_page::PersonShownText) -> Self {
        Self {
            bio: text.bio.map(BridgePersonBio::from_core),
            links: text
                .links
                .map(|links| links.into_iter().map(BridgeWebLink::from_core).collect()),
        }
    }
}

/// A library language: its tag, and its name in its own language, which a
/// language menu lists ("Svenska").
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLibraryLanguage {
    /// The language tag, in its canonical form.
    pub tag: String,
    pub name: String,
}

/// The library's languages in order, which only an admin changes.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLibraryLanguages {
    pub languages: Vec<BridgeLibraryLanguage>,
    /// Whether the member using this device can change the languages.
    pub can_change: bool,
    /// Whether a person editor shows its language control, which is while
    /// the library has more than one language.
    pub shows_language_control: bool,
}

impl BridgeLibraryLanguages {
    pub(crate) fn from_core(settings: bae_people::people::LibraryLanguagesSettings) -> Self {
        Self {
            languages: settings
                .languages
                .into_iter()
                .map(|language| BridgeLibraryLanguage { tag: language.tag, name: language.name })
                .collect(),
            can_change: settings.can_change,
            shows_language_control: settings.shows_language_control,
        }
    }
}

/// A change to one of a person's other printed names.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeNameChange {
    /// The name is now `name`; its credits follow.
    Rename { name: String },
    /// The name goes; its credits print the artist's own name.
    Remove,
}

/// A bio as a person's edit leaves its field.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeBioEdit {
    /// The field's text; blank text leaves the language with no bio.
    pub text: String,
    /// The source the person picked the text from. Without one, the bio keeps
    /// the source it has.
    pub picked: Option<BridgePersonSource>,
}

/// What the person changed in one language. A field it leaves none stays as
/// the person keeps it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLanguageTextEdit {
    pub language: String,
    pub bio: Option<BridgeBioEdit>,
    /// The field's web addresses, in order, which replace the language's
    /// links. Blank ones are no link.
    pub links: Option<BridgeLinksEdit>,
}

/// The web addresses a person set for one language, and the source they
/// picked them from.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLinksEdit {
    /// The field's web addresses, in order, which replace the language's
    /// links. Blank ones are no link.
    pub urls: Vec<String>,
    /// The source the person picked the links from. Links that change with
    /// no source picked have none; links left as they are keep theirs.
    pub source: Option<BridgePersonSource>,
}

/// A name a person set, and the source they picked it from.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeNameEdit {
    pub name: String,
    /// The source the person picked the name from. A name that changes with
    /// no source picked has none; a name left as it is keeps its source.
    pub source: Option<BridgePersonSource>,
}

/// What a person changed in a person's editor, which one write saves. What the
/// edit leaves out stays as the library holds it, so an app sends the fields
/// the person changed as they typed or picked them.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonEdit {
    pub name: Option<BridgeNameEdit>,
    /// The changed other names, each by its key.
    pub name_changes: HashMap<String, BridgeNameChange>,
    /// The other names the person added.
    pub added_names: Vec<String>,
    pub texts: Vec<BridgeLanguageTextEdit>,
}

impl BridgePersonEdit {
    /// The edit as core writes it. A blank name is refused as an artist's
    /// blank name is.
    pub(crate) fn into_core(self) -> Result<bae_records::PersonEdit, BridgeError> {
        let entered = |name: &str| bae_library::credit_name(name).map_err(BridgeError::from);
        Ok(bae_records::PersonEdit {
            name: self
                .name
                .map(|edit| {
                    Ok::<_, BridgeError>(bae_records::NameEdit {
                        name: entered(&edit.name)?,
                        source: edit.source.map(BridgePersonSource::into_core),
                    })
                })
                .transpose()?,
            name_changes: self
                .name_changes
                .into_iter()
                .map(|(key, change)| {
                    let change = match change {
                        BridgeNameChange::Rename { name } => {
                            bae_records::NameChange::Rename(entered(&name)?)
                        }
                        BridgeNameChange::Remove => bae_records::NameChange::Remove,
                    };
                    Ok((key, change))
                })
                .collect::<Result<_, BridgeError>>()?,
            added_names: self
                .added_names
                .iter()
                .map(|name| entered(name))
                .collect::<Result<_, _>>()?,
            texts: self
                .texts
                .into_iter()
                .map(|text| bae_records::LanguageTextEdit {
                    language: text.language,
                    bio: text.bio.map(|bio| bae_records::BioEdit {
                        text: bio.text,
                        picked: bio.picked.map(BridgePersonSource::into_core),
                    }),
                    links: text.links.map(|links| bae_records::LinksEdit {
                        urls: links.urls,
                        source: links.source.map(BridgePersonSource::into_core),
                    }),
                })
                .collect(),
        })
    }
}
