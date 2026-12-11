//! A person's edit (§2.3, "Editing a person"): the name, the other printed
//! names and each library language's bio and links, in one write, and the
//! per-language texts the page reads.

use super::person_edits::{
    person_to_edit_on, rename_person_on, PersonEditError, PersonEditRefusal,
};
use super::person_names::{add_person_other_name_on, change_person_other_names_on};
use super::*;
use crate::credits::OtherName;
use bae_store::WriteStatements as _;
use bae_types::person_link::PersonLink;
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::BTreeMap;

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

    /// The source a filled bio's source is.
    fn of_filled(source: bae_catalogs::person_fill::BioSource) -> Self {
        match source {
            bae_catalogs::person_fill::BioSource::Wikipedia => Self::Wikipedia,
            bae_catalogs::person_fill::BioSource::Discogs => Self::Discogs,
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

/// A bio as the person's edit leaves its field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BioEdit {
    /// The field's text; blank text leaves the language with no bio.
    pub text: String,
    /// The source the person picked the text from. Without one, the bio keeps
    /// the source it has.
    pub picked: Option<PersonSource>,
}

/// A name the person set, and the source they picked it from.
#[derive(Debug, Clone)]
pub struct NameEdit {
    pub name: bae_store::EnteredName,
    /// The source the person picked the name from. A name that changes with
    /// no source picked has none; a name left as it is keeps its source.
    pub source: Option<PersonSource>,
}

/// The web addresses the person set for one language, and the source they
/// picked them from.
#[derive(Debug, Clone)]
pub struct LinksEdit {
    /// The field's web addresses, in order, which replace the language's
    /// links. Blank ones are no link.
    pub urls: Vec<String>,
    /// The source the person picked the links from. Links that change with
    /// no source picked have none; links left as they are keep theirs.
    pub source: Option<PersonSource>,
}

/// What the person changed in one language. A field it leaves out stays as
/// the person keeps it.
#[derive(Debug, Clone)]
pub struct LanguageTextEdit {
    /// A language tag, kept in its canonical form.
    pub language: String,
    pub bio: Option<BioEdit>,
    pub links: Option<LinksEdit>,
}

/// A change to one of the person's other names.
#[derive(Debug, Clone)]
pub enum NameChange {
    /// The name is now this one; its credits follow.
    Rename(bae_store::EnteredName),
    /// The name goes; its credits print the artist's own name.
    Remove,
}

/// What a person changed in a person's editor, which one write saves. What the
/// edit leaves out stays as the library holds it.
#[derive(Debug, Clone, Default)]
pub struct PersonEdit {
    pub name: Option<NameEdit>,
    /// The changed other names, each by its key.
    pub name_changes: BTreeMap<String, NameChange>,
    /// The other names the person added.
    pub added_names: Vec<bae_store::EnteredName>,
    pub texts: Vec<LanguageTextEdit>,
}

/// What a person keeps in one language, as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageText {
    pub language: String,
    pub bio: Option<String>,
    pub bio_source: Option<String>,
    pub links_source: Option<String>,
    pub links: Vec<String>,
}

// What the artist each artist shows as keeps in each language: the bio with
// its source, and the links in the order given.
coven::fragment!(
    ShownPersonText complete {
        text_asked_person: String,
        text_language: String,
        text_bio: Option<String>,
        text_bio_source: Option<String>,
        text_links_source: Option<String>,
        text_links: json<Vec<String>>
    },
    r#"
    SELECT asked.person_id AS text_asked_person, text.language AS text_language,
           text.bio AS text_bio, text.bio_source AS text_bio_source,
           text.links_source AS text_links_source,
           (SELECT json_group_array(link.url ORDER BY link.position, link.id)
            FROM person_links AS link
            WHERE link.person_id = text.person_id
              AND link.language = text.language) AS text_links
    FROM @crate::records::browse_fragments::ShownPerson AS asked
    JOIN person_texts AS text ON text.person_id = asked.shown_person_id
"#
);

// The source the person picked the name of each artist from, as the artist it
// shows as has it.
coven::fragment!(
    ShownPersonNameSource complete {
        name_asked_person: String,
        name_source: Option<String>
    },
    r#"
    SELECT asked.person_id AS name_asked_person, named.name_source AS name_source
    FROM @crate::records::browse_fragments::ShownPerson AS asked
    JOIN people AS named ON named.id = asked.shown_person_id
"#
);

impl ShownPersonNameSource {
    /// The source the name was picked from; none for a name any other write
    /// gave.
    pub fn into_source(self) -> Result<Option<PersonSource>, DbError> {
        self.name_source.as_deref().map(PersonSource::from_key).transpose()
    }
}

impl ShownPersonText {
    /// The text as stored.
    pub fn into_language(self) -> LanguageText {
        LanguageText {
            language: self.text_language,
            bio: self.text_bio,
            bio_source: self.text_bio_source,
            links_source: self.text_links_source,
            links: self.text_links,
        }
    }

    /// The text as a page shows it.
    pub fn into_text(self) -> Result<PersonText, DbError> {
        self.into_language().into_text()
    }
}

/// What a person keeps in one language, as their page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonText {
    pub language: String,
    pub bio: Option<PersonBio>,
    /// The links in the order the person gave them, each with its site.
    pub links: Vec<PersonLink>,
    /// The source the person picked the links from; none for links any other
    /// write gave.
    pub links_source: Option<PersonSource>,
}

impl PersonBio {
    /// The bio stored as its text and its source's key, `None` where the
    /// person keeps neither.
    pub fn from_stored(
        text: Option<String>,
        source: Option<String>,
    ) -> Result<Option<Self>, DbError> {
        match (text, source) {
            (Some(text), Some(source)) => {
                Ok(Some(Self { text, source: PersonSource::from_key(&source)? }))
            }
            (None, None) => Ok(None),
            _ => Err(DbError::unreadable(
                "a person's bio",
                "the bio and its source are not both there",
            )),
        }
    }
}

/// The links stored as these addresses, in order, each with its site.
pub fn person_links(urls: &[String]) -> Result<Vec<PersonLink>, DbError> {
    urls.iter()
        .map(|url| {
            PersonLink::parse(url).map_err(|error| DbError::unreadable("a person's link", error))
        })
        .collect()
}

impl LanguageText {
    /// The text as a page shows it. A stored source or link that no write
    /// of bae makes is unreadable.
    pub fn into_text(self) -> Result<PersonText, DbError> {
        let bio = PersonBio::from_stored(self.bio, self.bio_source)?;
        let links = person_links(&self.links)?;
        let links_source = self.links_source.as_deref().map(PersonSource::from_key).transpose()?;
        Ok(PersonText { language: self.language, bio, links, links_source })
    }
}

// The source the person picked the name of the artist `artist` from, which a
// test reads.
#[cfg(test)]
coven::read!(
    NameSourceOfArtist(artist: String) { name_source: Option<String> },
    "SELECT name_source FROM people WHERE id = :artist"
);

// The ids of the links the artist `artist` keeps, which a test reads to
// see whether a write rewrote them.
#[cfg(test)]
coven::read!(
    LinkIdsOfPerson(artist: String),
    r#"
    SELECT link.id FROM person_links AS link
    WHERE link.person_id = :artist
    ORDER BY link.language, link.position
"#
);

// What the artist `artist` shows as keeps in each language, in tag order,
// which a test reads.
#[cfg(test)]
coven::read!(
    TextsOfPerson(artist: String),
    r#"
    SELECT text.*
    FROM @crate::records::person_edit::ShownPersonText AS text
    WHERE text.text_asked_person = :artist
    ORDER BY text.text_language
"#
);

coven::write!(
    KeepPersonText(
        person_id: &'p str,
        language: &'p str,
        bio: Option<&'p str>,
        bio_source: Option<&'p str>,
    ),
    r#"
    INSERT INTO person_texts (person_id, language, bio, bio_source)
    VALUES (:person_id, :language, :bio, :bio_source)
    ON CONFLICT (person_id, language) DO UPDATE
        SET bio = excluded.bio, bio_source = excluded.bio_source
"#
);

coven::write!(
    DeletePersonText(person_id: &'p str, language: &'p str),
    "DELETE FROM person_texts WHERE person_id = :person_id AND language = :language"
);

coven::write!(
    DeletePersonLinks(person_id: &'p str, language: &'p str),
    "DELETE FROM person_links WHERE person_id = :person_id AND language = :language"
);

coven::write!(
    SetLinksSource(person_id: &'p str, language: &'p str, links_source: Option<&'p str>),
    r#"
    UPDATE person_texts SET links_source = :links_source
    WHERE person_id = :person_id AND language = :language
"#
);

coven::write!(
    SetNameSource(person_id: &'p str, name_source: &'p str),
    "UPDATE people SET name_source = :name_source WHERE id = :person_id"
);

coven::write!(
    KeepPersonLink(id: &'p str, person_id: &'p str, language: &'p str, url: &'p str, position: i64),
    r#"
    INSERT INTO person_links (id, person_id, language, url, position)
    VALUES (:id, :person_id, :language, :url, :position)
"#
);

/// `texts` with each language in canonical form and named once, and each link
/// a trimmed web address.
fn checked(texts: Vec<LanguageTextEdit>) -> Result<Vec<LanguageTextEdit>, PersonEditRefusal> {
    let tags = bae_util::name_key::canonical_tags(texts.iter().map(|text| text.language.as_str()))
        .map_err(|error| match error {
            bae_util::name_key::TagListError::Invalid(error) => {
                PersonEditRefusal::InvalidLanguage(error.tag)
            }
            bae_util::name_key::TagListError::Repeated(tag) => {
                PersonEditRefusal::InvalidLanguage(tag)
            }
        })?;
    texts
        .into_iter()
        .zip(tags)
        .map(|(text, language)| {
            let links = text
                .links
                .map(|links| {
                    let urls = links
                        .urls
                        .iter()
                        .filter(|link| !link.trim().is_empty())
                        .map(|link| {
                            PersonLink::parse(link)
                                .map(|link| link.url)
                                .map_err(|error| PersonEditRefusal::InvalidLink(error.0))
                        })
                        .collect::<Result<Vec<String>, PersonEditRefusal>>()?;
                    Ok::<_, PersonEditRefusal>(LinksEdit { urls, source: links.source })
                })
                .transpose()?;
            Ok(LanguageTextEdit { language, bio: text.bio, links })
        })
        .collect()
}

// What the artist `artist` shows as keeps in the language `language`; no row
// when it keeps nothing in it.
coven::read!(
    TextInLanguage(artist: String, language: String),
    r#"
    SELECT text.*
    FROM @crate::records::person_edit::ShownPersonText AS text
    WHERE text.text_asked_person = :artist AND text.text_language = :language
"#
);

/// What the artist `artist` keeps in the language `language`, as its page
/// shows it; none when it keeps nothing there.
fn stored_text_on(
    conn: &WriteContext<'_>,
    artist: &str,
    language: &str,
) -> Result<Option<PersonText>, DbError> {
    let statement =
        TextInLanguageParams { artist: artist.to_owned(), language: language.to_owned() };
    bae_store::statement_optional(conn, &statement)?.map(|row| row.text.into_text()).transpose()
}

/// What an artist is to keep in one language: the bio, the links in order and
/// the source the links were picked from.
struct TextTarget<'a> {
    bio: Option<PersonBio>,
    links: Vec<&'a str>,
    links_source: Option<PersonSource>,
}

/// Make what the artist keeps in `language`, stored as `stored`, what
/// `target` says, writing only what changes. A language left with no bio and
/// no links keeps no row.
fn write_text_on(
    conn: &WriteContext<'_>,
    artist: &str,
    language: &str,
    stored: Option<&PersonText>,
    target: TextTarget<'_>,
    link_ids: &mut impl Iterator<Item = String>,
) -> Result<(), DbError> {
    let TextTarget { bio, links, links_source } = target;
    let stored_bio = stored.and_then(|text| text.bio.as_ref());
    let stored_links: Vec<&str> =
        stored.iter().flat_map(|text| text.links.iter()).map(|link| link.url.as_str()).collect();
    let stored_links_source = stored.and_then(|text| text.links_source);
    let bio_changes = bio.as_ref() != stored_bio;
    let links_change = links != stored_links;
    let source_changes = links_source != stored_links_source;
    if !bio_changes && !links_change && !source_changes {
        return Ok(());
    }
    if bio.is_none() && links.is_empty() {
        conn.run(&DeletePersonTextParams { person_id: artist, language })?;
        return Ok(());
    }
    if stored.is_none() || bio_changes {
        conn.run(&KeepPersonTextParams {
            person_id: artist,
            language,
            bio: bio.as_ref().map(|bio| bio.text.as_str()),
            bio_source: bio.as_ref().map(|bio| bio.source.as_str()),
        })?;
    }
    if links_change {
        conn.run(&DeletePersonLinksParams { person_id: artist, language })?;
        for (position, url) in links.iter().enumerate() {
            let id = link_ids.next().expect("an id for each link");
            conn.run(&KeepPersonLinkParams {
                id: &id,
                person_id: artist,
                language,
                url,
                position: position as i64,
            })?;
        }
    }
    if links_change || source_changes {
        conn.run(&SetLinksSourceParams {
            person_id: artist,
            language,
            links_source: links_source.map(PersonSource::as_str),
        })?;
    }
    Ok(())
}

/// Apply `edit` to what the artist keeps in its language, writing only what it
/// changes. A bio keeps its source unless the person picked one, and a
/// language left with no bio and no links keeps no row.
fn edit_text_on(
    conn: &WriteContext<'_>,
    artist: &str,
    edit: &LanguageTextEdit,
    link_ids: &mut impl Iterator<Item = String>,
) -> Result<(), PersonEditError> {
    let language = edit.language.as_str();
    let stored = stored_text_on(conn, artist, language)?;
    let stored_bio = stored.as_ref().and_then(|text| text.bio.as_ref());
    let stored_links: Vec<&str> =
        stored.iter().flat_map(|text| text.links.iter()).map(|link| link.url.as_str()).collect();

    let bio = match &edit.bio {
        None => stored_bio.cloned(),
        Some(typed) => match typed.text.trim() {
            "" => None,
            text => {
                let source =
                    typed.picked.or_else(|| stored_bio.map(|bio| bio.source)).ok_or_else(|| {
                        WriteError::Refused(PersonEditRefusal::BioWithoutSource(
                            language.to_owned(),
                        ))
                    })?;
                Some(PersonBio { text: text.to_owned(), source })
            }
        },
    };
    let links: Vec<&str> = match &edit.links {
        None => stored_links.clone(),
        Some(links) => links.urls.iter().map(String::as_str).collect(),
    };
    let links_change = links != stored_links;
    let stored_links_source = stored.as_ref().and_then(|text| text.links_source);
    let links_source = if links.is_empty() {
        None
    } else {
        match &edit.links {
            None => stored_links_source,
            Some(links) => links.source.or_else(|| stored_links_source.filter(|_| !links_change)),
        }
    };
    let target = TextTarget { bio, links, links_source };
    Ok(write_text_on(conn, artist, language, stored.as_ref(), target, link_ids)?)
}

/// Give the artist `artist` what `filled` gives it in its language where the
/// artist keeps nothing of that field: the bio where it keeps no bio, and the
/// links, with no source picked, where it keeps no link.
pub(super) fn fill_text_on(
    conn: &WriteContext<'_>,
    artist: &str,
    filled: &bae_catalogs::person_fill::FilledText,
    link_ids: &mut impl Iterator<Item = String>,
) -> Result<(), DbError> {
    let language = filled.language.as_str();
    let stored = stored_text_on(conn, artist, language)?;
    let stored_bio = stored.as_ref().and_then(|text| text.bio.clone());
    let bio = stored_bio.or_else(|| {
        filled.bio.as_ref().map(|bio| PersonBio {
            text: bio.text.clone(),
            source: PersonSource::of_filled(bio.source),
        })
    });
    let stored_links: Vec<&str> =
        stored.iter().flat_map(|text| text.links.iter()).map(|link| link.url.as_str()).collect();
    let target = if stored_links.is_empty() {
        TextTarget {
            bio,
            links: filled.links.iter().map(String::as_str).collect(),
            links_source: None,
        }
    } else {
        TextTarget {
            bio,
            links: stored_links,
            links_source: stored.as_ref().and_then(|text| text.links_source),
        }
    };
    write_text_on(conn, artist, language, stored.as_ref(), target, link_ids)
}

impl Records {
    /// Change the artist `person_id` as `edit` says, in one write: its name,
    /// its other names, and the bio and links of each language the edit
    /// changes. A new name keeps the artist's sort name only when it folds to
    /// the old one. A link that is no web address, a tag that is no language
    /// or one named twice, another name the artist no longer holds, a new bio
    /// with no source, and an artist the library no longer holds as one of its
    /// own are refused, and nothing is written.
    pub async fn edit_person(
        &self,
        person_id: &str,
        edit: PersonEdit,
    ) -> Result<(), PersonEditError> {
        let texts = checked(edit.texts).map_err(WriteError::Refused)?;
        let link_ids: Vec<String> = texts
            .iter()
            .flat_map(|text| text.links.iter().flat_map(|links| links.urls.iter()))
            .map(|_| self.ids.new_id().to_string())
            .collect();
        let artist = person_id.to_owned();
        // The source the person picked the name from, when they set a name.
        let name_picked = edit.name.as_ref().and_then(|edit| edit.source);
        let name = edit.name.map(|edit| OtherName::of(edit.name.as_str()));
        let name_changes: BTreeMap<String, Option<OtherName>> = edit
            .name_changes
            .into_iter()
            .map(|(key, change)| {
                let renamed = match change {
                    NameChange::Rename(name) => Some(OtherName::of(name.as_str())),
                    NameChange::Remove => None,
                };
                (key, renamed)
            })
            .collect();
        let added: Vec<OtherName> =
            edit.added_names.iter().map(|name| OtherName::of(name.as_str())).collect();
        let now = self.store.now_utc().to_rfc3339();
        self.store
            .write(move |sql| {
                let held = person_to_edit_on(&sql, &artist)?;
                let name = name.as_ref().filter(|name| name.name != held.name);
                let own = name.map_or(held.name_key.as_str(), |name| name.key.as_str());
                change_person_other_names_on(&sql, &artist, own, &name_changes, &now)?;
                for added in &added {
                    add_person_other_name_on(&sql, &artist, own, added, &now)?;
                }
                if let Some(name) = name {
                    rename_person_on(&sql, &held, name)?;
                }
                if let Some(source) = name_picked {
                    sql.run(&SetNameSourceParams {
                        person_id: &artist,
                        name_source: source.as_str(),
                    })?;
                }
                let mut link_ids = link_ids.into_iter();
                for text in &texts {
                    edit_text_on(&sql, &artist, text, &mut link_ids)?;
                }
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
#[path = "person_edit_tests.rs"]
mod tests;
