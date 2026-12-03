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
    /// The library's languages in order, one marked as the language the
    /// fields show, for the editor's language control; none while the
    /// library has one language, which shows no control.
    pub languages: Option<Vec<EditLanguage>>,
}

/// A library language the editor's language control offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditLanguage {
    pub language: bae_people::people::LibraryLanguageName,
    /// Whether the editor's fields show this language.
    pub selected: bool,
}

// A row for each library language, in the library's order, with the text the
// artist `artist` shows as keeps in it and the source of the artist's name:
// `selected` marks the language `chosen`, else the library's first, which the
// editor's fields show; a language is a row even when the person keeps nothing
// in it, `several` is whether the library has more than one, and no row for
// an artist the library doesn't hold.
coven::read!(
    writer PersonEditTextRow(artist: String, chosen: Option<String>)
        { selected: bool, several: bool },
    r#"
    SELECT language.*, shown.*, named.*,
           language.language_code = COALESCE(
               (SELECT picked.language_code
                FROM @bae_people::people::library_languages::LibraryLanguage AS picked
                WHERE picked.language_code = :chosen),
               (SELECT first.language_code
                FROM @bae_people::people::library_languages::LibraryLanguage AS first
                ORDER BY first.language_position
                LIMIT 1)) AS selected,
           COUNT(*) OVER () > 1 AS several
    FROM @bae_people::people::library_languages::LibraryLanguage AS language
    JOIN @bae_records::records::browse_fragments::ShownArtist AS asked
      ON asked.artist_id = :artist
    JOIN @bae_records::records::person_edit::ShownArtistNameSource AS named
      ON named.name_asked_artist = asked.artist_id
    LEFT JOIN @bae_records::records::person_edit::ShownArtistText AS shown
           ON shown.text_asked_artist = asked.artist_id
          AND shown.text_language = language.language_code
    ORDER BY language.language_position
"#
);

impl LibraryViews {
    /// The library language the editor of `artist` shows when it asks for
    /// `chosen`, which the text read decides: `chosen` while the library keeps
    /// it, else the library's first. None for an artist the library doesn't
    /// hold.
    pub async fn person_edit_language(
        &self,
        artist: &str,
        chosen: Option<&str>,
    ) -> Result<Option<String>, bae_store::DbError> {
        let rows = self
            .store
            .read_rows(PersonEditTextRowParams {
                artist: artist.to_string(),
                chosen: chosen.map(str::to_string),
            })
            .await?;
        Ok(rows.into_iter().find(|row| row.selected).map(|row| row.language.into_tag()))
    }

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
                    chosen: request.language.clone(),
                }))
            })
            .process(|_, rows| {
                let Some(rows) = rows.map(|(_, rows)| rows).filter(|rows| !rows.is_empty()) else {
                    return Ok(None);
                };
                let several = rows.iter().any(|row| row.several);
                let mut languages = Vec::with_capacity(rows.len());
                let mut chosen = None;
                for row in rows {
                    let tag = row.language.into_tag();
                    languages.push(EditLanguage {
                        language: bae_people::people::LibraryLanguageName::of(tag.clone())?,
                        selected: row.selected,
                    });
                    if row.selected {
                        chosen = Some((tag, row.named, row.shown));
                    }
                }
                let (language, named, shown) = chosen.ok_or_else(|| {
                    bae_store::DbError::unreadable("the editor's language", "no language chosen")
                })?;
                let name_source = named.into_source()?;
                let text = match shown {
                    Some(shown) => shown.into_text()?,
                    None => bae_records::PersonText {
                        language,
                        bio: None,
                        links: Vec::new(),
                        links_source: None,
                    },
                };
                Ok(Some(PersonEditText {
                    name_source,
                    text,
                    languages: several.then_some(languages),
                }))
            })
    }
}

#[cfg(test)]
#[path = "person_editor_tests.rs"]
mod tests;
