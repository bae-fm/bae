//! A person's bio and links in each library language, and the edit that
//! changes them with the person's names.

use crate::BridgeError;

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

/// What a person keeps in one language.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonText {
    /// A language tag in its canonical form.
    pub language: String,
    pub bio: Option<BridgePersonBio>,
    /// In the order the person gave them.
    pub links: Vec<BridgeWebLink>,
}

/// What a person keeps, one entry for each language they keep text in.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonTexts {
    pub texts: Vec<BridgePersonText>,
}

impl BridgePersonTexts {
    pub(crate) fn from_core(texts: Vec<bae_records::PersonText>) -> Self {
        Self {
            texts: texts
                .into_iter()
                .map(|text| BridgePersonText {
                    language: text.language,
                    bio: text.bio.map(BridgePersonBio::from_core),
                    links: text.links.into_iter().map(BridgeWebLink::from_core).collect(),
                })
                .collect(),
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

/// The library's languages in order, which only an admin changes.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLibraryLanguages {
    /// Language tags in their canonical form.
    pub languages: Vec<String>,
    /// Whether the member using this device can change the languages.
    pub can_change: bool,
}

impl BridgeLibraryLanguages {
    pub(crate) fn from_core(settings: bae_people::people::LibraryLanguagesSettings) -> Self {
        Self { languages: settings.languages, can_change: settings.can_change }
    }
}

/// A change to one of a person's other printed names.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeOtherNameEdit {
    /// The name keyed `key` is now `name`; its credits follow.
    Rename { key: String, name: String },
    /// The name keyed `key` goes; its credits print the person's own name.
    Remove { key: String },
}

/// What a person keeps in one language after an edit: the language's whole bio
/// and links, which replace what they kept in it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLanguageTextEdit {
    pub language: String,
    pub bio: Option<BridgePersonBio>,
    /// Web addresses, in order.
    pub links: Vec<String>,
}

/// Everything an edit of a person writes, in one write.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonEdit {
    pub name: String,
    pub other_names: Vec<BridgeOtherNameEdit>,
    /// The languages the edit changes; a language it leaves out stays.
    pub texts: Vec<BridgeLanguageTextEdit>,
}

impl BridgePersonEdit {
    /// The edit as core writes it. A blank name is refused as an artist's
    /// blank name is.
    pub(crate) fn into_core(self) -> Result<bae_records::PersonEdit, BridgeError> {
        let entered = |name: &str| bae_library::credit_name(name).map_err(BridgeError::from);
        Ok(bae_records::PersonEdit {
            name: entered(&self.name)?,
            other_names: self
                .other_names
                .into_iter()
                .map(|change| match change {
                    BridgeOtherNameEdit::Rename { key, name } => {
                        Ok(bae_records::OtherNameEdit::Rename { key, name: entered(&name)? })
                    }
                    BridgeOtherNameEdit::Remove { key } => {
                        Ok(bae_records::OtherNameEdit::Remove { key })
                    }
                })
                .collect::<Result<_, BridgeError>>()?,
            texts: self
                .texts
                .into_iter()
                .map(|text| bae_records::LanguageTextEdit {
                    language: text.language,
                    bio: text.bio.map(|bio| bae_records::PersonBio {
                        text: bio.text,
                        source: bio.source.into_core(),
                    }),
                    links: text.links,
                })
                .collect(),
        })
    }
}
