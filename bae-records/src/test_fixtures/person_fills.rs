//! What a test of another crate reads of a person a fill stored: their text
//! in each language and the bands they are in.

use crate::records::person_edit::LanguageText;

// What the person `person` shows as keeps in each language, in tag order.
coven::read!(
    writer FilledTextsOf(person: String),
    r#"
    SELECT text.*
    FROM @crate::records::person_edit::ShownPersonText AS text
    WHERE text.text_asked_person = :person
    ORDER BY text.text_language
"#
);

// The people at the other end of the memberships of `person`, each as the
// person it shows as: with `as_band`, its members, else its bands.
coven::read!(
    writer FilledBandsOf(person: String, as_band: bool),
    r#"
    SELECT entry.*
    FROM @crate::records::person_members::PersonMembershipEntry(artist: :person, as_band: :as_band) AS entry
    ORDER BY entry.entry_person
"#
);

/// What the person `person` keeps in each language, in tag order.
pub async fn texts_of(store: &bae_store::Store, person: &str) -> Vec<LanguageText> {
    let rows = store.read_rows(FilledTextsOfParams { person: person.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.text.into_language()).collect()
}

/// The ids of the bands the person `person` is a member of.
pub async fn bands_of(store: &bae_store::Store, person: &str) -> Vec<String> {
    let rows = store
        .read_rows(FilledBandsOfParams { person: person.to_string(), as_band: false })
        .await
        .unwrap();
    rows.into_iter().map(|row| row.entry.entry_person).collect()
}
