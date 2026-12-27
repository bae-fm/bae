//! A person's bio and links: what their page shows in the device's language
//! (§2.3), and what their editor shows in the library language its fields
//! show ("Editing a person"; §5.3).

use crate::types::{
    BridgeEditLanguage, BridgePersonBio, BridgePersonEditTextRequest, BridgePersonSource,
    BridgeWebLink,
};
use bae_store::{DbError, Store};

// The bio and links the artist `artist` shows as keeps in the language the
// page shows: the library language equal to the device's tag, else the first
// with its primary subtag, else the library's first; and the page of the
// Discogs record they link, with the address their main picture came from. No
// row for an artist the library doesn't hold.
coven::read!(
    PersonShownTextOf(artist: String, device: String) {
        text_bio: json<Option<bae_records::PersonBio>>,
        text_links: json<Option<Vec<String>>>,
    }
    record Option<BridgePersonShownText> {
        bio: Option<crate::types::BridgePersonBio> =
            crate::reads::person_text::bio(text_bio),
        links: Option<Vec<crate::types::BridgeWebLink>> =
            crate::reads::person_text::shown_links(text_links)?,
        discogs_page: Option<url::Url> =
            crate::reads::person_text::head_discogs_page(
                text_bio, picture_origin_url, discogs_artist_id
            )?,
    },
    r#"
    SELECT shown.text_bio, shown.text_links, named.discogs_artist_id, main.picture_origin_url
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @bae_records::records::browse_fragments::PersonRecord AS named
      ON named.person_id = asked.shown_person_id
    LEFT JOIN @bae_records::records::person_pictures::KeptPersonPicture AS main
           ON main.picture_person = asked.shown_person_id AND main.picture_is_main
    LEFT JOIN @bae_records::records::person_edit::ShownPersonText AS shown
           ON shown.text_asked_person = asked.person_id
          AND shown.text_language = COALESCE(
          (SELECT language.language_code
           FROM @bae_members::profiles::library_languages::LibraryLanguage AS language
           WHERE language.language_code = :device),
          (SELECT language.language_code
           FROM @bae_members::profiles::library_languages::LibraryLanguage AS language
           WHERE CASE WHEN instr(language.language_code, '-') > 0
                      THEN substr(language.language_code, 1, instr(language.language_code, '-') - 1)
                      ELSE language.language_code END
               = CASE WHEN instr(:device, '-') > 0
                      THEN substr(:device, 1, instr(:device, '-') - 1)
                      ELSE :device END
           ORDER BY language.language_position
           LIMIT 1),
          (SELECT language.language_code
           FROM @bae_members::profiles::library_languages::LibraryLanguage AS language
           ORDER BY language.language_position
           LIMIT 1))
    WHERE asked.person_id = :artist
"#
);

// What the editor of the artist `artist` shows as shows: the source of the
// artist's name, and the bio and links of one library language, the language
// `chosen`, else the library's first. A language is shown even when the person
// keeps nothing in it. `languages` lists the library's languages in order, and
// is NULL while the library has one. No row for an artist the library doesn't
// hold, or while the library has no language.
coven::read!(
    PersonEditTextOf(artist: String, chosen: Option<String>)
    {
        text_bio: json<Option<bae_records::PersonBio>>,
        text_links: json<Option<Vec<String>>>,
        languages: json<Option<Vec<String>>>,
    }
    record Option<BridgePersonEditText> {
        name_source: Option<crate::types::BridgePersonSource> =
            crate::reads::person_text::source(name_source)?,
        links_source: Option<crate::types::BridgePersonSource> =
            crate::reads::person_text::source(text_links_source)?,
        language,
        bio: Option<crate::types::BridgePersonBio> =
            crate::reads::person_text::bio(text_bio),
        links: Vec<crate::types::BridgeWebLink> = crate::reads::person_text::links(text_links)?,
        languages: Option<Vec<crate::types::BridgeEditLanguage>> =
            crate::reads::person_text::edit_languages(languages, language)?,
        discogs_page: Option<url::Url> =
            crate::reads::person_text::linked_discogs_page(discogs_artist_id)?,
    },
    r#"
    SELECT named.name_source, chosen.language_code AS language, shown.text_links_source,
           shown.text_bio, shown.text_links, record.discogs_artist_id,
           (SELECT CASE WHEN COUNT(*) > 1
                        THEN json_group_array(listed.language_code
                                              ORDER BY listed.language_position) END
            FROM @bae_members::profiles::library_languages::LibraryLanguage AS listed)
               AS languages
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @bae_records::records::person_edit::ShownPersonNameSource AS named
      ON named.name_asked_person = asked.person_id
    JOIN @bae_records::records::browse_fragments::PersonRecord AS record
      ON record.person_id = asked.shown_person_id
    JOIN @bae_members::profiles::library_languages::LibraryLanguage AS chosen
      ON chosen.language_code = COALESCE(
          (SELECT picked.language_code
           FROM @bae_members::profiles::library_languages::LibraryLanguage AS picked
           WHERE picked.language_code = :chosen),
          (SELECT first.language_code
           FROM @bae_members::profiles::library_languages::LibraryLanguage AS first
           ORDER BY first.language_position
           LIMIT 1))
    LEFT JOIN @bae_records::records::person_edit::ShownPersonText AS shown
           ON shown.text_asked_person = asked.person_id
          AND shown.text_language = chosen.language_code
    WHERE asked.person_id = :artist
"#
);

/// The bio with its source, as the apps read it.
pub(crate) fn bio(bio: Option<bae_records::PersonBio>) -> Option<BridgePersonBio> {
    bio.map(BridgePersonBio::from_core)
}

/// The links kept as these addresses; none for a language the person keeps
/// nothing in.
pub(crate) fn links(urls: Option<Vec<String>>) -> Result<Vec<BridgeWebLink>, DbError> {
    let links = bae_records::person_links(&urls.unwrap_or_default())?;
    Ok(links.into_iter().map(BridgeWebLink::from_core).collect())
}

/// The links a page shows, none when the shown language has no links.
pub(crate) fn shown_links(
    urls: Option<Vec<String>>,
) -> Result<Option<Vec<BridgeWebLink>>, DbError> {
    let links = links(urls)?;
    Ok((!links.is_empty()).then_some(links))
}

/// The page of the Discogs record a person's page head names beside Discogs'
/// data: the record they link, when the shown bio is Discogs' or their main
/// picture came from an address of Discogs.
pub(crate) fn head_discogs_page(
    bio: Option<bae_records::PersonBio>,
    picture_origin: Option<String>,
    discogs_artist_id: Option<String>,
) -> Result<Option<url::Url>, DbError> {
    let discogs_picture = from_discogs_address(picture_origin)?;
    let discogs_bio = bio.is_some_and(|bio| bio.source == bae_records::PersonSource::Discogs);
    discogs_page_beside(discogs_bio || discogs_picture, discogs_artist_id)
}

/// Whether the kept picture that names `origin` as the address it came from
/// was copied from Discogs.
pub(crate) fn from_discogs_address(origin: Option<String>) -> Result<bool, DbError> {
    let origin = bae_store::url_column::decode("person_images.origin_url", origin.as_deref())?;
    Ok(origin.is_some_and(|origin| bae_catalogs::remote_image::served_by_discogs(&origin)))
}

/// The page of the Discogs record a person links, for a part of a screen that
/// `shows_discogs` data. Each write that gives a person data from Discogs needs
/// their record, so a person shown with that data and none is damaged.
pub(crate) fn discogs_page_beside(
    shows_discogs: bool,
    discogs_artist_id: Option<String>,
) -> Result<Option<url::Url>, DbError> {
    if !shows_discogs {
        return Ok(None);
    }
    let id = discogs_artist_id
        .ok_or_else(|| DbError::unreadable("people.discogs_artist_id", None::<&str>))?;
    discogs_record_page(&id).map(Some)
}

/// The page of the Discogs record a person links, none when they link none.
pub(crate) fn linked_discogs_page(
    discogs_artist_id: Option<String>,
) -> Result<Option<url::Url>, DbError> {
    discogs_artist_id.map(|id| discogs_record_page(&id)).transpose()
}

/// The address of the page of the Discogs artist `id`.
pub(crate) fn discogs_record_page(id: &str) -> Result<url::Url, DbError> {
    let address = bae_catalogs::catalog::LookupCatalog::Discogs.artist_address(id);
    url::Url::parse(&address)
        .map_err(|_unparsed| DbError::unreadable("people.discogs_artist_id", id))
}

/// The source stored under the key `source`.
pub(crate) fn source(source: Option<String>) -> Result<Option<BridgePersonSource>, DbError> {
    let source = source.as_deref().map(bae_records::PersonSource::from_key).transpose()?;
    Ok(source.map(BridgePersonSource::from_core))
}

/// The library's languages as the editor's language control offers them, the
/// language `shown` selected; none while the library has one language.
pub(crate) fn edit_languages(
    tags: Option<Vec<String>>,
    shown: String,
) -> Result<Option<Vec<BridgeEditLanguage>>, DbError> {
    tags.map(|tags| {
        tags.into_iter()
            .map(|tag| {
                let selected = tag == shown;
                let language = bae_members::profiles::LibraryLanguageName::of(tag)?;
                Ok(BridgeEditLanguage { tag: language.tag, name: language.name, selected })
            })
            .collect()
    })
    .transpose()
}

/// Follow the bio and links `artist`'s page shows for a device set to
/// `device_language`, a language tag: nothing when the person keeps no text in
/// the language the page shows. A tag that is no language is refused.
pub fn subscribe_person_shown_text(
    store: &Store,
    artist: &str,
    device_language: &str,
) -> Result<coven::LiveQuery<BridgePersonShownText, DbError>, bae_util::name_key::InvalidLanguage> {
    let device = bae_util::name_key::NameKeys::for_language(device_language)?.tag().to_string();
    Ok(store.subscribe(PersonShownTextOfParams { artist: artist.to_string(), device }).process(
        |rows| {
            Ok(PersonShownTextOfRow::records(rows)?.unwrap_or(BridgePersonShownText {
                bio: None,
                links: None,
                discogs_page: None,
            }))
        },
    ))
}

fn edit_text_read(artist: &str, chosen: Option<&str>) -> PersonEditTextOfParams {
    PersonEditTextOfParams { artist: artist.to_string(), chosen: chosen.map(str::to_string) }
}

/// Follow the text the editor's fields show for the library language `chosen`
/// of `artist`: none for a person the library doesn't hold.
pub fn follow_person_edit_text(
    store: &Store,
    artist: &str,
    chosen: Option<&str>,
) -> coven::LiveQuery<Option<BridgePersonEditText>, DbError> {
    store
        .subscribe(edit_text_read(artist, chosen))
        .process(|rows| Ok(PersonEditTextOfRow::records(rows)?))
}

/// Follow the text the editor's fields show for the request set through the
/// query's request handle, nothing until one is. The value is none for a
/// person the library doesn't hold.
pub fn subscribe_person_edit_text(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgePersonEditTextRequest>,
    Option<BridgePersonEditText>,
    DbError,
> {
    store
        .subscribe_reconfigurable(None::<BridgePersonEditTextRequest>, |request| {
            Ok(coven::Maybe::new(request.clone(), |request| {
                edit_text_read(&request.person_id, request.language.as_deref())
            }))
        })
        .process(|_, rows| {
            let records = rows.map(|(_, rows)| PersonEditTextOfRow::records(rows));
            Ok(records.transpose()?.flatten())
        })
}

#[cfg(test)]
#[path = "person_text_tests.rs"]
mod tests;
