use std::collections::{BTreeMap, HashMap};

use bae_bridge_people::{
    bridge_person_edit_is_savable, BridgeLanguageTextEdit, BridgeNameChange, BridgeNameEdit,
    BridgePersonEdit,
};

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
