//! A person's bio and links in each library language, and the edit that
//! changes them with the person's names.

use bae_bridge_shared::{BridgeError, BridgeLinkSite};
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

/// The name of a person source, the same in every language.
#[uniffi::export]
pub fn bridge_person_source_name(source: BridgePersonSource) -> String {
    source.into_core().name().to_string()
}

/// A bio and the source it came from.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePersonBio {
    pub text: String,
    pub source: BridgePersonSource,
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
    pub(crate) fn from_core(link: bae_types::person_link::PersonLink) -> Self {
        Self {
            opens_at_once: link.site.opens_at_once(),
            site: BridgeLinkSite::from_core(link.site),
            url: link.url,
        }
    }
}

impl BridgePersonBio {
    pub(crate) fn from_core(bio: bae_records::PersonBio) -> Self {
        Self { text: bio.text, source: BridgePersonSource::from_core(bio.source) }
    }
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

/// A change to one of a person's other names.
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
        let entered = |name: &str| crate::credit_name(name).map_err(BridgeError::from);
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

/// Whether core takes every name `edit` saves: an edit with a blank name is
/// refused whole, so an editor offers Save only when this holds.
#[uniffi::export]
pub fn bridge_person_edit_is_savable(edit: BridgePersonEdit) -> bool {
    edit.into_core().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An edit that renames one name to `renamed` and adds `added`.
    fn edit(renamed: &str, added: &str) -> BridgePersonEdit {
        BridgePersonEdit {
            name: None,
            name_changes: HashMap::from([(
                "key".to_string(),
                BridgeNameChange::Rename { name: renamed.to_string() },
            )]),
            added_names: vec![added.to_string()],
            texts: Vec::new(),
        }
    }

    #[test]
    fn an_edit_with_a_blank_name_is_not_savable() {
        assert!(bridge_person_edit_is_savable(edit("Test Person", "Other Name")));
        assert!(!bridge_person_edit_is_savable(edit(" \n ", "Other Name")));
        assert!(!bridge_person_edit_is_savable(edit("Test Person", "")));
    }
}
