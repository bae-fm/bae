//! A person's edit (§2.3, "Editing a person"): the name, the other printed
//! names and each library language's bio and links, in one write, and the
//! per-language texts the page reads.

use super::artist_edits::{artist_to_edit_on, ArtistEditError, ArtistEditRefusal};
use super::*;
use crate::credits::CreditName;
use bae_store::WriteStatements as _;
use bae_types::person_link::PersonLink;
use bae_util::timestamp::StoredTimestamp as _;

/// A source a bio comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonSource {
    Wikipedia,
    Discogs,
    MusicBrainz,
}

impl PersonSource {
    fn as_str(self) -> &'static str {
        match self {
            Self::Wikipedia => "wikipedia",
            Self::Discogs => "discogs",
            Self::MusicBrainz => "musicbrainz",
        }
    }

    /// The source a stored key names.
    pub fn from_key(key: &str) -> Result<Self, DbError> {
        match key {
            "wikipedia" => Ok(Self::Wikipedia),
            "discogs" => Ok(Self::Discogs),
            "musicbrainz" => Ok(Self::MusicBrainz),
            _ => Err(DbError::unreadable("a bio's source", format!("{key:?} is no source"))),
        }
    }
}

/// A bio and the source it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonBio {
    pub text: String,
    pub source: PersonSource,
}

/// What a person keeps in one language after an edit: the language's whole
/// bio and links, which replace what they kept in it.
#[derive(Debug, Clone)]
pub struct LanguageTextEdit {
    /// A language tag, kept in its canonical form.
    pub language: String,
    pub bio: Option<PersonBio>,
    /// Web addresses, in order.
    pub links: Vec<String>,
}

/// A change to one of the person's other printed names.
#[derive(Debug, Clone)]
pub enum OtherNameEdit {
    /// The name keyed `key` is now `name`; its credits follow.
    Rename { key: String, name: bae_store::EnteredName },
    /// The name keyed `key` goes; its credits print the person's own name.
    Remove { key: String },
}

/// Everything an edit of a person writes.
#[derive(Debug, Clone)]
pub struct PersonEdit {
    pub name: bae_store::EnteredName,
    pub other_names: Vec<OtherNameEdit>,
    /// The languages the edit changes; a language it leaves out stays.
    pub texts: Vec<LanguageTextEdit>,
}

// The bios and links the artist the parent row is keeps, one entry for each
// language, in tag order.
coven::fragment!(
    ArtistTexts on artists {
        struct LanguageText {
            language: String,
            bio: Option<String>,
            bio_source: Option<String>,
            links: Vec<String>,
        }
        texts: json<Vec<LanguageText>>,
    },
    r#"
    SELECT json_group_array(json_object(
               'language', text.language,
               'bio', text.bio,
               'bio_source', text.bio_source,
               'links', json((SELECT json_group_array(link.url ORDER BY link.position, link.id)
                              FROM artist_links AS link
                              WHERE link.artist_id = text.artist_id
                                AND link.language = text.language)))
               ORDER BY text.language) AS texts
    FROM artist_texts AS text
    WHERE text.artist_id = @parent.id
"#
);

// The texts ([`ArtistTexts`]) of the artist each artist shows as, which is
// the artist whose page shows them.
coven::fragment!(
    ShownArtistTexts,
    r#"
    SELECT asked.artist_id AS texts_asked_artist,
           @crate::records::person_edit::ArtistTexts(parent: shown) AS texts
    FROM @crate::records::browse_fragments::ShownArtist AS asked
    JOIN artists AS shown ON shown.id = asked.shown_artist_id
"#
);

// What the artist each artist shows as keeps in each language: the bio with
// its source, and the links in the order given.
coven::fragment!(
    ShownArtistText {
        text_asked_artist: String,
        text_language: String,
        text_bio: Option<String>,
        text_bio_source: Option<String>,
        text_links: json<Vec<String>>
    },
    r#"
    SELECT asked.artist_id AS text_asked_artist, text.language AS text_language,
           text.bio AS text_bio, text.bio_source AS text_bio_source,
           (SELECT json_group_array(link.url ORDER BY link.position, link.id)
            FROM artist_links AS link
            WHERE link.artist_id = text.artist_id
              AND link.language = text.language) AS text_links
    FROM @crate::records::browse_fragments::ShownArtist AS asked
    JOIN artist_texts AS text ON text.artist_id = asked.shown_artist_id
"#
);

impl ShownArtistText {
    /// The text as a page shows it.
    pub fn into_text(self) -> Result<PersonText, DbError> {
        LanguageText {
            language: self.text_language,
            bio: self.text_bio,
            bio_source: self.text_bio_source,
            links: self.text_links,
        }
        .into_text()
    }
}

impl ShownArtistTexts {
    /// The texts, one for each language.
    pub fn into_languages(self) -> Vec<LanguageText> {
        self.texts.texts
    }
}

/// What a person keeps in one language, as their page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonText {
    pub language: String,
    pub bio: Option<PersonBio>,
    /// The links in the order the person gave them, each with its site.
    pub links: Vec<PersonLink>,
}

impl LanguageText {
    /// The text as a page shows it. A stored source or link that no write
    /// of bae makes is unreadable.
    pub fn into_text(self) -> Result<PersonText, DbError> {
        let bio = match (self.bio, self.bio_source) {
            (Some(text), Some(source)) => {
                Some(PersonBio { text, source: PersonSource::from_key(&source)? })
            }
            (None, None) => None,
            _ => {
                return Err(DbError::unreadable(
                    "a person's bio",
                    "the bio and its source are not both there",
                ))
            }
        };
        let links = self
            .links
            .iter()
            .map(|link| {
                PersonLink::parse(link)
                    .map_err(|error| DbError::unreadable("a person's link", error))
            })
            .collect::<Result<_, _>>()?;
        Ok(PersonText { language: self.language, bio, links })
    }
}

// [`ArtistTexts`] of the artist `artist`, which a test reads.
#[cfg(test)]
coven::read!(
    writer TextsOfArtist(artist: String),
    r#"
    SELECT @crate::records::person_edit::ArtistTexts(parent: artist) AS texts
    FROM artists AS artist
    WHERE artist.id = :artist
"#
);

coven::write!(
    KeepArtistText(
        artist_id: &'p str,
        language: &'p str,
        bio: Option<&'p str>,
        bio_source: Option<&'p str>,
    ),
    r#"
    INSERT INTO artist_texts (artist_id, language, bio, bio_source)
    VALUES (:artist_id, :language, :bio, :bio_source)
    ON CONFLICT (artist_id, language) DO UPDATE
        SET bio = excluded.bio, bio_source = excluded.bio_source
"#
);

coven::write!(
    DeleteArtistText(artist_id: &'p str, language: &'p str),
    "DELETE FROM artist_texts WHERE artist_id = :artist_id AND language = :language"
);

coven::write!(
    DeleteArtistLinks(artist_id: &'p str, language: &'p str),
    "DELETE FROM artist_links WHERE artist_id = :artist_id AND language = :language"
);

coven::write!(
    KeepArtistLink(id: &'p str, artist_id: &'p str, language: &'p str, url: &'p str, position: i64),
    r#"
    INSERT INTO artist_links (id, artist_id, language, url, position)
    VALUES (:id, :artist_id, :language, :url, :position)
"#
);

/// `texts` with each language in canonical form and named once, and each link
/// a trimmed web address.
fn checked(texts: Vec<LanguageTextEdit>) -> Result<Vec<LanguageTextEdit>, ArtistEditRefusal> {
    let tags = bae_util::name_key::canonical_tags(texts.iter().map(|text| text.language.as_str()))
        .map_err(|error| match error {
            bae_util::name_key::TagListError::Invalid(error) => {
                ArtistEditRefusal::InvalidLanguage(error.tag)
            }
            bae_util::name_key::TagListError::Repeated(tag) => {
                ArtistEditRefusal::InvalidLanguage(tag)
            }
        })?;
    texts
        .into_iter()
        .zip(tags)
        .map(|(text, language)| {
            let links = text
                .links
                .iter()
                .map(|link| {
                    PersonLink::parse(link)
                        .map(|link| link.url)
                        .map_err(|error| ArtistEditRefusal::InvalidLink(error.0))
                })
                .collect::<Result<_, _>>()?;
            Ok(LanguageTextEdit { language, bio: text.bio, links })
        })
        .collect()
}

/// Replace what the artist keeps in `text`'s language. A language with no bio
/// and no links keeps no row.
fn write_text_on(
    conn: &WriteContext<'_>,
    artist: &str,
    text: &LanguageTextEdit,
    link_ids: &mut impl Iterator<Item = String>,
) -> Result<(), DbError> {
    let language = text.language.as_str();
    if text.bio.is_none() && text.links.is_empty() {
        conn.run(&DeleteArtistTextParams { artist_id: artist, language })?;
        return Ok(());
    }
    let bio = text.bio.as_ref();
    conn.run(&KeepArtistTextParams {
        artist_id: artist,
        language,
        bio: bio.map(|bio| bio.text.as_str()),
        bio_source: bio.map(|bio| bio.source.as_str()),
    })?;
    conn.run(&DeleteArtistLinksParams { artist_id: artist, language })?;
    for (position, url) in text.links.iter().enumerate() {
        let id = link_ids.next().expect("an id for each link");
        conn.run(&KeepArtistLinkParams {
            id: &id,
            artist_id: artist,
            language,
            url,
            position: position as i64,
        })?;
    }
    Ok(())
}

impl Records {
    /// Change the artist `artist_id` as `edit` says, in one write: its name,
    /// its other names, and the bio and links of each language the edit
    /// names. A new name keeps the artist's sort name only when it folds to
    /// the old one. A link that is no web address, a tag that is no language
    /// or one named twice, and an artist the library no longer holds as one
    /// of its own are refused, and nothing is written.
    pub async fn edit_person(
        &self,
        artist_id: &str,
        edit: PersonEdit,
    ) -> Result<(), ArtistEditError> {
        let texts = checked(edit.texts).map_err(WriteError::Refused)?;
        let link_ids: Vec<String> = texts
            .iter()
            .flat_map(|text| text.links.iter())
            .map(|_| self.ids.new_id().to_string())
            .collect();
        let artist = artist_id.to_owned();
        let name = CreditName::of(edit.name.as_str());
        let other_names = edit.other_names;
        let now = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| {
                let held = artist_to_edit_on(&sql, &artist)?;
                let sort_name = held.sort_name.as_deref().filter(|_| held.name_key == name.key);
                super::artist_edits::name_artist_on(&sql, &artist, &name, sort_name)?;
                for change in &other_names {
                    match change {
                        OtherNameEdit::Rename { key, name: renamed } => {
                            super::artist_credit_names::rename_credit_name_beside(
                                &sql,
                                &artist,
                                &name.key,
                                key,
                                &CreditName::of(renamed.as_str()),
                                &now,
                            )?;
                        }
                        OtherNameEdit::Remove { key } => {
                            super::artist_credit_names::remove_credit_name_on(&sql, &artist, key)?;
                        }
                    }
                }
                let mut link_ids = link_ids.into_iter();
                for text in &texts {
                    write_text_on(&sql, &artist, text, &mut link_ids)?;
                }
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
#[path = "person_edit_tests.rs"]
mod tests;
