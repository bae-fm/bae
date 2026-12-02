//! What a person's editor reads beyond the person's head: the bio and links
//! of the library language its fields show (§2.3, "Editing a person"; §5.3).

use super::*;

/// What the editor's text read is asked: the person, and the library language
/// the fields show, or `None` for the library's first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersonEditTextRequest {
    pub artist_id: String,
    pub language: Option<String>,
}

/// What the editor's fields show: the source the name was picked from, and the
/// bio and links of one library language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonEditText {
    /// The source the person picked the name from; none for a name any other
    /// write gave.
    pub name_source: Option<bae_records::PersonSource>,
    pub text: bae_records::PersonText,
}

// The text the artist `artist` shows as keeps in the library language
// `selected`, else in the library's first language, with the source of the
// artist's name; the language is a row even when the person keeps nothing in
// it, and no row for an artist the library doesn't hold.
coven::read!(
    writer PersonEditTextRow(artist: String, selected: Option<String>),
    r#"
    SELECT language.*, shown.*, named.*
    FROM @bae_people::people::library_languages::LibraryLanguage AS language
    JOIN @bae_records::records::browse_fragments::ShownArtist AS asked
      ON asked.artist_id = :artist
    JOIN @bae_records::records::person_edit::ShownArtistNameSource AS named
      ON named.name_asked_artist = asked.artist_id
    LEFT JOIN @bae_records::records::person_edit::ShownArtistText AS shown
           ON shown.text_asked_artist = asked.artist_id
          AND shown.text_language = language.language_code
    WHERE language.language_code = COALESCE(
        (SELECT chosen.language_code
         FROM @bae_people::people::library_languages::LibraryLanguage AS chosen
         WHERE chosen.language_code = :selected),
        (SELECT first.language_code
         FROM @bae_people::people::library_languages::LibraryLanguage AS first
         ORDER BY first.language_position
         LIMIT 1))
"#
);

impl LibraryViews {
    /// Follow the text the editor's fields show for `initial`, or nothing.
    /// The editor switches language, or person, through the request handle.
    /// The value is none for a person the library doesn't hold.
    pub fn subscribe_person_edit_text(
        &self,
        initial: Option<PersonEditTextRequest>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<PersonEditTextRequest>,
        Option<PersonEditText>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |request| {
                Ok(coven::Maybe::new(request.clone(), |request| PersonEditTextRowParams {
                    artist: request.artist_id.clone(),
                    selected: request.language.clone(),
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<PersonEditTextRowParams, _>(rows))
                    .transpose()?
                    .flatten();
                row.map(|row| {
                    let language = row.language.into_tag();
                    let name_source = row.named.into_source()?;
                    let text = match row.shown {
                        Some(shown) => shown.into_text()?,
                        None => bae_records::PersonText {
                            language,
                            bio: None,
                            links: Vec::new(),
                            links_source: None,
                        },
                    };
                    Ok(PersonEditText { name_source, text })
                })
                .transpose()
            })
    }
}

#[cfg(test)]
#[path = "person_editor_tests.rs"]
mod tests;
