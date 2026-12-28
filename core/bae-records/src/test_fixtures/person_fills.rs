//! What a test of another crate reads of a person a fill stored: their text
//! in each language, what MusicBrainz says of them, their members and the
//! bands they are in.

use crate::records::person_edit::LanguageText;

// What the person `person` shows as keeps in each language, in tag order.
coven::read!(
    FilledTextsOf(person: String),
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
    FilledBandsOf(person: String, as_band: bool),
    r#"
    SELECT entry.*
    FROM @crate::records::person_members::PersonMembershipEntry(artist: :person, as_band: :as_band) AS entry
    ORDER BY entry.entry_person
"#
);

// The pictures kept for the person `person`.
coven::read!(
    FilledPicturesOf(person: String),
    r#"
    SELECT picture.*
    FROM @crate::records::person_pictures::KeptPersonPicture AS picture
    WHERE picture.picture_person = :person
"#
);

// What MusicBrainz says of the person `person`; no row when it says nothing.
coven::read!(
    FilledDescriptionOf(person: String),
    r#"
    SELECT description.*
    FROM @crate::records::browse_fragments::PersonDescriptionRecord AS description
    WHERE description.id = :person
"#
);

/// What MusicBrainz says of the person `person`, as stored.
pub async fn description_of(
    store: &bae_store::Store,
    person: &str,
) -> Option<bae_catalogs::musicbrainz::MbArtistSays> {
    let rows =
        store.read_rows(FilledDescriptionOfParams { person: person.to_string() }).await.unwrap();
    rows.into_iter().next().map(|row| row.description.into_says())
}

/// What the person `person` keeps in each language, in tag order.
pub async fn texts_of(store: &bae_store::Store, person: &str) -> Vec<LanguageText> {
    let rows = store.read_rows(FilledTextsOfParams { person: person.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.text.into_language()).collect()
}

/// The addresses the pictures kept for the person `person` were copied from.
pub async fn picture_origins_of(store: &bae_store::Store, person: &str) -> Vec<Option<String>> {
    let rows =
        store.read_rows(FilledPicturesOfParams { person: person.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.picture.picture_origin_url).collect()
}

/// The ids of the pictures kept for the person `person`.
pub async fn picture_ids_of(store: &bae_store::Store, person: &str) -> Vec<String> {
    let rows =
        store.read_rows(FilledPicturesOfParams { person: person.to_string() }).await.unwrap();
    rows.into_iter().map(|row| row.picture.picture_id).collect()
}

/// The ids of the members of the person `person`.
pub async fn members_of(store: &bae_store::Store, person: &str) -> Vec<String> {
    let rows = store
        .read_rows(FilledBandsOfParams { person: person.to_string(), as_band: true })
        .await
        .unwrap();
    rows.into_iter().map(|row| row.entry.entry_person).collect()
}

/// The ids of the bands the person `person` is a member of.
pub async fn bands_of(store: &bae_store::Store, person: &str) -> Vec<String> {
    let rows = store
        .read_rows(FilledBandsOfParams { person: person.to_string(), as_band: false })
        .await
        .unwrap();
    rows.into_iter().map(|row| row.entry.entry_person).collect()
}
