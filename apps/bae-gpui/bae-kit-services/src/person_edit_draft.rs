use std::collections::{BTreeMap, HashMap};

use bae_bridge_people::{
    bridge_person_edit_is_savable, BridgeLanguageTextEdit, BridgeNameChange, BridgeNameEdit,
    BridgePersonEdit, BridgePersonEditText, BridgePersonSource,
};
use url::Url;

/// The editor's pending changes, independent of the fields its live reads show.
#[derive(Default)]
pub struct PersonEditDraft {
    pub name: Option<BridgeNameEdit>,
    texts: BTreeMap<String, BridgeLanguageTextEdit>,
    pub added_names: Vec<String>,
    name_changes: HashMap<String, BridgeNameChange>,
}

impl PersonEditDraft {
    pub fn name_changes(&self) -> &HashMap<String, BridgeNameChange> {
        &self.name_changes
    }

    pub fn rename(&mut self, key: String, name: String) {
        if !matches!(self.name_changes.get(&key), Some(BridgeNameChange::Remove)) {
            self.name_changes.insert(key, BridgeNameChange::Rename { name });
        }
    }

    pub fn remove(&mut self, key: String) {
        self.name_changes.insert(key, BridgeNameChange::Remove);
    }

    pub fn text(&mut self, language: String) -> &mut BridgeLanguageTextEdit {
        self.texts.entry(language.clone()).or_insert(BridgeLanguageTextEdit {
            language,
            bio: None,
            links: None,
        })
    }

    /// What the person changed in `language`, none while its fields are as the library has them.
    pub fn text_edit(&self, language: &str) -> Option<&BridgeLanguageTextEdit> {
        self.texts.get(language)
    }

    /// The source of the name field's value beside `text`.
    pub fn name_source(&self, text: &BridgePersonEditText) -> Option<BridgePersonSource> {
        self.name.as_ref().and_then(|name| name.source).or(text.name_source)
    }

    /// The source of the bio field's value in the language `text` shows.
    pub fn bio_source(&self, text: &BridgePersonEditText) -> Option<BridgePersonSource> {
        let picked = self.text_edit(&text.language).and_then(|edit| edit.bio.as_ref());
        picked.and_then(|bio| bio.picked).or_else(|| text.bio.as_ref().map(|bio| bio.source))
    }

    /// The source of the links field's value in the language `text` shows.
    pub fn links_source(&self, text: &BridgePersonEditText) -> Option<BridgePersonSource> {
        let picked = self.text_edit(&text.language).and_then(|edit| edit.links.as_ref());
        picked.and_then(|links| links.source).or(text.links_source)
    }

    /// The page the data notice after the fields opens: the linked Discogs record's, while a
    /// field of the language `text` shows has a value from Discogs.
    pub fn discogs_page<'a>(&self, text: &'a BridgePersonEditText) -> Option<&'a Url> {
        let sources = [self.name_source(text), self.bio_source(text), self.links_source(text)];
        text.discogs_page.as_ref().filter(|_| sources.contains(&Some(BridgePersonSource::Discogs)))
    }

    /// The write Save sends, none while the person changed nothing.
    pub fn edit(&self) -> Option<BridgePersonEdit> {
        let texts: Vec<_> = self
            .texts
            .values()
            .filter(|text| text.bio.is_some() || text.links.is_some())
            .cloned()
            .collect();
        if self.name.is_none()
            && self.name_changes.is_empty()
            && self.added_names.is_empty()
            && texts.is_empty()
        {
            return None;
        }
        Some(BridgePersonEdit {
            name: self.name.clone(),
            name_changes: self.name_changes.clone(),
            added_names: self.added_names.clone(),
            texts,
        })
    }

    /// Whether core takes what Save sends: it refuses a name with no words.
    pub fn is_savable(&self) -> bool {
        self.edit().is_none_or(bridge_person_edit_is_savable)
    }
}
