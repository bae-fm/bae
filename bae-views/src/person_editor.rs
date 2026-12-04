//! What a person's editor reads beyond the person's head: the bio and links
//! of the library language its fields show (§2.3, "Editing a person"; §5.3).

use super::*;

/// What the editor's text read is asked: the person, and the library language
/// the fields show, or `None` for the library's first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersonEditTextRequest {
    pub person_id: String,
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
    pub language: bae_members::profiles::LibraryLanguageName,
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
                FROM @bae_members::profiles::library_languages::LibraryLanguage AS picked
                WHERE picked.language_code = :chosen),
               (SELECT first.language_code
                FROM @bae_members::profiles::library_languages::LibraryLanguage AS first
                ORDER BY first.language_position
                LIMIT 1)) AS selected,
           COUNT(*) OVER () > 1 AS several
    FROM @bae_members::profiles::library_languages::LibraryLanguage AS language
    JOIN @bae_records::records::browse_fragments::ShownPerson AS asked
      ON asked.person_id = :artist
    JOIN @bae_records::records::person_edit::ShownPersonNameSource AS named
      ON named.name_asked_person = asked.person_id
    LEFT JOIN @bae_records::records::person_edit::ShownPersonText AS shown
           ON shown.text_asked_person = asked.person_id
          AND shown.text_language = language.language_code
    ORDER BY language.language_position
"#
);

impl LibraryViews {
    /// Follow the text the editor's fields show for the library language
    /// `chosen` of `artist`, as [`Self::subscribe_person_edit_text`] shows it:
    /// none for a person the library doesn't hold.
    pub fn follow_person_edit_text(
        &self,
        artist: &str,
        chosen: Option<&str>,
    ) -> coven::LiveQuery<Option<PersonEditText>, bae_store::DbError> {
        self.store
            .subscribe(PersonEditTextRowParams {
                artist: artist.to_string(),
                chosen: chosen.map(str::to_string),
            })
            .process(person_edit_text)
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
                    artist: request.person_id.clone(),
                    chosen: request.language.clone(),
                }))
            })
            .process(|_, rows| person_edit_text(rows.map(|(_, rows)| rows).unwrap_or_default()))
    }
}

/// The text the editor shows, from a row for each library language: none
/// without a row, for a person the library doesn't hold.
fn person_edit_text(
    rows: Vec<PersonEditTextRowRow>,
) -> Result<Option<PersonEditText>, bae_store::DbError> {
    if rows.is_empty() {
        return Ok(None);
    }
    let several = rows.iter().any(|row| row.several);
    let mut languages = Vec::with_capacity(rows.len());
    let mut chosen = None;
    for row in rows {
        let tag = row.language.into_tag();
        languages.push(EditLanguage {
            language: bae_members::profiles::LibraryLanguageName::of(tag.clone())?,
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
        None => {
            bae_records::PersonText { language, bio: None, links: Vec::new(), links_source: None }
        }
    };
    Ok(Some(PersonEditText { name_source, text, languages: several.then_some(languages) }))
}

#[cfg(test)]
#[path = "person_editor_tests.rs"]
mod tests;
