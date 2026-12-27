//! The pictures kept for a person (§2.3, "Pictures"): all of them with their
//! count, one of them, and which source pictures the library keeps a copy of.
//! Each read answers for the artist the asked one shows as after merges.

use bae_store::{DbError, Store};

// What a screen shows of each kept picture.
coven::fragment!(
    ListedKeptPicture { picture_version: Option<String>, picture_is_main: bool },
    r#"
    SELECT kept.picture_id, kept.picture_origin_url, kept.picture_version, kept.picture_is_main
    FROM @bae_records::records::person_pictures::KeptPersonPicture AS kept
"#
);

// How many pictures are kept for the artist `artist` shows as.
coven::fragment!(
    KeptPictureCount(artist: String) { pictures: i64 },
    r#"
    SELECT COUNT(*) AS pictures
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @bae_records::records::person_pictures::KeptPersonPicture AS kept
      ON kept.picture_person = asked.shown_person_id
    WHERE asked.person_id = :artist
"#
);

// The pictures kept for the artist `artist` shows as, in the order they were
// kept, and how many there are; no row for a person with no kept picture.
coven::read!(
    PersonPicturesOf(artist: String)
    record Option<BridgePersonPictures> {
        pictures: Vec<BridgePersonPicture> {
            picture_id = listed.picture_id,
            image: Option<bae_bridge_shared::BridgeImageRef> =
                crate::reads::person_pictures::image(listed.picture_id, listed.picture_version),
            is_main = listed.picture_is_main,
            origin_url = listed.picture_origin_url,
            discogs_page: Option<url::Url> =
                crate::reads::person_pictures::discogs_page(
                    listed.picture_origin_url, discogs_artist_id
                )?,
        },
        count: u32 = checked counted.pictures,
    },
    r#"
    SELECT listed.*, counted.*, named.discogs_artist_id
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @bae_records::records::browse_fragments::PersonRecord AS named
      ON named.person_id = asked.shown_person_id
    JOIN @bae_records::records::person_pictures::KeptPersonPicture AS kept
      ON kept.picture_person = asked.shown_person_id
    JOIN @crate::reads::person_pictures::ListedKeptPicture AS listed
      ON listed.picture_id = kept.picture_id
    JOIN @crate::reads::person_pictures::KeptPictureCount(artist: :artist) AS counted ON 1
    WHERE asked.person_id = :artist
    ORDER BY kept.picture_position, kept.picture_id
"#
);

// The picture `picture` kept for the artist `artist` shows as; no row when
// the person keeps no such picture.
coven::read!(
    PersonPictureOf(artist: String, picture: String)
    record Option<BridgePersonPicture> {
        picture_id = listed.picture_id,
        image: Option<bae_bridge_shared::BridgeImageRef> =
            crate::reads::person_pictures::image(listed.picture_id, listed.picture_version),
        is_main = listed.picture_is_main,
        origin_url = listed.picture_origin_url,
        discogs_page: Option<url::Url> =
            crate::reads::person_pictures::discogs_page(
                listed.picture_origin_url, discogs_artist_id
            )?,
    },
    r#"
    SELECT listed.*, named.discogs_artist_id
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @bae_records::records::browse_fragments::PersonRecord AS named
      ON named.person_id = asked.shown_person_id
    JOIN @bae_records::records::person_pictures::KeptPersonPicture AS kept
      ON kept.picture_person = asked.shown_person_id
    JOIN @crate::reads::person_pictures::ListedKeptPicture AS listed
      ON listed.picture_id = kept.picture_id
    WHERE asked.person_id = :artist AND listed.picture_id = :picture
"#
);

// For each address in the JSON list `urls`, in its order, whether a picture
// kept for the artist `artist` shows as copies the source picture at it.
coven::read!(
    SourcePicturesKept(artist: String, urls: String) { kept: bool },
    r#"
    SELECT EXISTS (
               SELECT 1
               FROM @bae_records::records::browse_fragments::ShownPerson AS asked
               JOIN @bae_records::records::person_pictures::KeptPersonPicture AS kept
                 ON kept.picture_person = asked.shown_person_id
               WHERE asked.person_id = :artist
                 AND kept.picture_origin_url = asked_url.value) AS kept
    FROM json_each(:urls) AS asked_url
    ORDER BY asked_url.key
"#
);

/// A kept picture's bytes by version; none while its file has no version.
pub(crate) fn image(
    picture_id: String,
    version: Option<String>,
) -> Option<bae_bridge_shared::BridgeImageRef> {
    bae_records::person_picture_ref(&picture_id, version)
}

/// The page of the Discogs record the person links, beside a kept picture that
/// was copied from Discogs.
pub(crate) fn discogs_page(
    origin_url: Option<String>,
    discogs_artist_id: Option<String>,
) -> Result<Option<url::Url>, DbError> {
    let from_discogs = crate::reads::person_text::from_discogs_address(origin_url)?;
    crate::reads::person_text::discogs_page_beside(from_discogs, discogs_artist_id)
}

/// Follow the pictures kept for `artist`, in the order they were kept.
pub(crate) fn subscribe_person_pictures(
    store: &Store,
    artist: &str,
) -> coven::LiveQuery<crate::types::BridgePersonPictures, DbError> {
    store.subscribe(PersonPicturesOfParams { artist: artist.to_string() }).process(|rows| {
        Ok(PersonPicturesOfRow::records(rows)?
            .unwrap_or(crate::types::BridgePersonPictures { pictures: Vec::new(), count: 0 }))
    })
}

/// Follow the picture `picture` kept for `artist`; none once the person keeps
/// no such picture.
pub(crate) fn subscribe_person_picture(
    store: &Store,
    artist: &str,
    picture: &str,
) -> coven::LiveQuery<Option<crate::types::BridgePersonPicture>, DbError> {
    store
        .subscribe(PersonPictureOfParams {
            artist: artist.to_string(),
            picture: picture.to_string(),
        })
        .process(|rows| Ok(PersonPictureOfRow::records(rows)?))
}

/// Follow, for the source pictures at the addresses the request lists, whether
/// a picture kept for `artist` copies each, in the list's order. The read
/// starts with no address; the caller moves it to others through the request
/// handle.
pub(crate) fn subscribe_source_pictures_kept(
    store: &Store,
    artist: &str,
) -> coven::ReconfigurableLiveQuery<Vec<String>, Vec<(String, bool)>, DbError> {
    let artist = artist.to_string();
    store
        .subscribe_reconfigurable(Vec::new(), move |urls| {
            Ok(SourcePicturesKeptParams {
                artist: artist.clone(),
                urls: serde_json::json!(urls).to_string(),
            })
        })
        .process(|urls, rows| {
            Ok(urls.iter().cloned().zip(rows.into_iter().map(|row| row.kept)).collect())
        })
}

/// Follow whether a picture kept for `artist` copies the source picture at
/// `url`.
pub(crate) fn subscribe_source_picture_kept(
    store: &Store,
    artist: &str,
    url: &str,
) -> coven::LiveQuery<bool, DbError> {
    store
        .subscribe(SourcePicturesKeptParams {
            artist: artist.to_string(),
            urls: serde_json::json!([url]).to_string(),
        })
        .process(|rows| Ok(bae_store::exactly_one::<SourcePicturesKeptParams, _>(rows)?.kept))
}

#[cfg(test)]
#[path = "person_pictures_tests.rs"]
mod tests;
