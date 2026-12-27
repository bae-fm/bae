//! The bio and links a person's page shows, in the device's language, and its
//! editor shows, one library language at a time.

use super::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;

const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
const OTHER: &str = "0a1b2c3d-0001-4000-8000-000000000002";

/// A library of two people.
async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .artist(OTHER, "Other Name")
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

async fn text_for(
    db: &Store,
    artist: &str,
    language: Option<&str>,
) -> Option<BridgePersonEditText> {
    let request = BridgePersonEditTextRequest {
        person_id: artist.to_string(),
        language: language.map(str::to_string),
    };
    let mut query = subscribe_person_edit_text(db);
    query.requests().set(Some(request)).unwrap();
    query.next_inline().await.unwrap().result.unwrap()
}

async fn shown_text(db: &Store, device: &str) -> BridgePersonShownText {
    subscribe_person_shown_text(db, PERSON, device).unwrap().next_inline().await.unwrap().unwrap()
}

fn picked(language: &str, text: &str) -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: language.to_string(),
        bio: Some(bae_records::BioEdit {
            text: text.to_string(),
            picked: Some(bae_records::PersonSource::Wikipedia),
        }),
        links: Some(bae_records::LinksEdit {
            urls: vec![format!("https://example.test/{language}")],
            source: None,
        }),
    }
}

async fn set_languages(db: &Store, tags: &[&str]) {
    bae_members::Profiles::new(db.clone(), coven::FileBudget::for_test())
        .set_library_languages(tags.iter().map(|tag| tag.to_string()).collect())
        .await
        .unwrap();
}

/// The person [`seeded`] gives a library of English, Swedish and German, with
/// words in the first two.
async fn seeded_in_three_languages() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = seeded().await;
    set_languages(&db, &["en", "sv", "de"]).await;
    let edit = bae_records::PersonEdit {
        texts: vec![picked("en", "English words."), picked("sv", "Svenska ord.")],
        ..Default::default()
    };
    test_records(&db).edit_person(PERSON, edit).await.unwrap();
    (db, tmp)
}

/// The languages the editor's control offers, in the library's order, each
/// with whether the fields show it.
fn marked(text: &BridgePersonEditText) -> Vec<(String, bool)> {
    text.languages
        .as_ref()
        .unwrap()
        .iter()
        .map(|language| (language.tag.clone(), language.selected))
        .collect()
}

fn selected(shown: &str) -> Vec<(String, bool)> {
    ["en", "sv", "de"].map(|tag| (tag.to_string(), tag == shown)).to_vec()
}

#[tokio::test]
async fn the_editor_shows_the_asked_library_language() {
    let (db, _tmp) = seeded_in_three_languages().await;

    let swedish = text_for(&db, PERSON, Some("sv")).await.unwrap();

    assert_eq!(marked(&swedish), selected("sv"));
    assert_eq!(swedish.language, "sv");
    assert_eq!(swedish.bio.unwrap().text, "Svenska ord.");
    assert_eq!(swedish.links[0].url, "https://example.test/sv");
}

/// What the editor shows for `asked`, when that names no language the library
/// keeps: the library's first.
async fn shows_the_first_language(asked: Option<&str>) {
    let (db, _tmp) = seeded_in_three_languages().await;

    let first = text_for(&db, PERSON, asked).await.unwrap();

    assert_eq!(marked(&first), selected("en"));
    assert_eq!(
        (first.language.as_str(), first.bio.unwrap().text.as_str()),
        ("en", "English words.")
    );
}

#[tokio::test]
async fn the_editor_asked_for_no_language_shows_the_first() {
    shows_the_first_language(None).await;
}

#[tokio::test]
async fn the_editor_asked_for_a_language_the_library_lacks_shows_the_first() {
    shows_the_first_language(Some("fr")).await;
}

#[tokio::test]
async fn a_language_the_person_keeps_nothing_in_shows_no_text() {
    let (db, _tmp) = seeded_in_three_languages().await;

    let german = text_for(&db, PERSON, Some("de")).await.unwrap();

    assert_eq!(marked(&german), selected("de"));
    assert_eq!(german.language, "de");
    assert!(german.bio.is_none() && german.links.is_empty());
}

/// A library with one language offers no language to pick.
#[tokio::test]
async fn a_library_with_one_language_offers_no_language_control() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["en"]).await;
    assert!(text_for(&db, PERSON, None).await.unwrap().languages.is_none());
}

/// An artist merged away shows the text of the artist it shows as, and an
/// artist the library lacks shows nothing.
#[tokio::test]
async fn the_editor_follows_merges_and_misses_nobody() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let edit =
        bae_records::PersonEdit { texts: vec![picked("en", "Words.")], ..Default::default() };
    records.edit_person(PERSON, edit).await.unwrap();
    records.merge_people(PERSON, OTHER, bae_records::KeptName::This).await.unwrap();

    assert_eq!(text_for(&db, OTHER, None).await.unwrap().bio.unwrap().text, "Words.");
    assert!(text_for(&db, "0a1b2c3d-0001-4000-8000-0000000000ff", None).await.is_none());
}

/// The editor names the source the person picked the name and the language's
/// links from, and follows the person as they pick others.
#[tokio::test]
async fn the_editor_names_the_sources_of_the_name_and_links() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let first = text_for(&db, PERSON, None).await.unwrap();
    assert_eq!((first.name_source, first.links_source), (None, None));

    let edit = bae_records::PersonEdit {
        name: Some(bae_records::NameEdit {
            name: bae_store::EnteredName::parse("Picked Name").unwrap(),
            source: Some(bae_records::PersonSource::Discogs),
        }),
        texts: vec![{
            let mut edit = picked("en", "Words.");
            edit.links.as_mut().unwrap().source = Some(bae_records::PersonSource::MusicBrainz);
            edit
        }],
        ..Default::default()
    };
    records.edit_person(PERSON, edit).await.unwrap();

    let shown = text_for(&db, PERSON, None).await.unwrap();
    assert_eq!(shown.name_source, Some(BridgePersonSource::Discogs));
    assert_eq!(shown.links_source, Some(BridgePersonSource::MusicBrainz));
}

fn bio_edit(text: &str, source: bae_records::PersonSource) -> Option<bae_records::BioEdit> {
    Some(bae_records::BioEdit { text: text.to_string(), picked: Some(source) })
}

fn english_bio() -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: "en".to_string(),
        bio: bio_edit("A bio.", bae_records::PersonSource::Wikipedia),
        links: Some(bae_records::LinksEdit {
            urls: vec!["https://en.wikipedia.org/wiki/X".to_string()],
            source: None,
        }),
    }
}

fn edit_with(texts: Vec<bae_records::LanguageTextEdit>) -> bae_records::PersonEdit {
    bae_records::PersonEdit { texts, ..bae_records::PersonEdit::default() }
}

fn german_bio() -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: "de".to_string(),
        bio: bio_edit("Eine Biografie.", bae_records::PersonSource::Wikipedia),
        links: None,
    }
}

fn british_bio() -> bae_records::LanguageTextEdit {
    bae_records::LanguageTextEdit {
        language: "en-GB".to_string(),
        bio: bio_edit("A British bio.", bae_records::PersonSource::Discogs),
        links: Some(bae_records::LinksEdit {
            urls: vec!["https://example.test/gb".to_string()],
            source: None,
        }),
    }
}

/// The page shows the text of the device's language when it is a library
/// language, matching the exact tag first and then the primary subtag, and
/// otherwise the text of the library's first language. A language with no
/// links has no links.
#[tokio::test]
async fn the_shown_text_follows_the_device_language() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["en", "de"]).await;
    test_records(&db)
        .edit_person(PERSON, edit_with(vec![english_bio(), german_bio()]))
        .await
        .unwrap();

    let german = shown_text(&db, "de-AT").await;
    assert_eq!(german.bio.as_ref().unwrap().text, "Eine Biografie.");
    assert!(german.links.is_none(), "the German text has no links");

    let english = shown_text(&db, "en-US").await;
    assert_eq!(english.bio.as_ref().unwrap().text, "A bio.");
    assert_eq!(english.links.as_ref().unwrap().len(), 1);

    let other = shown_text(&db, "fr").await;
    assert_eq!(other.bio.as_ref().unwrap().text, "A bio.", "a device language the library lacks");
}

/// A device language matches a library language by its exact tag before one
/// with the same primary subtag, and by the primary subtag when no tag is
/// exact.
#[tokio::test]
async fn an_exact_tag_beats_a_primary_subtag() {
    let (db, _tmp) = seeded().await;
    // The British bio is Discogs', which takes their Discogs record.
    test_records(&db)
        .link_person_catalog_record_for_test(PERSON, LookupCatalog::Discogs, "510001")
        .await
        .unwrap();
    set_languages(&db, &["de", "en-GB", "en"]).await;
    test_records(&db)
        .edit_person(PERSON, edit_with(vec![english_bio(), british_bio()]))
        .await
        .unwrap();

    assert_eq!(shown_text(&db, "en").await.bio.unwrap().text, "A bio.");
    assert_eq!(shown_text(&db, "en-GB").await.bio.unwrap().text, "A British bio.");
    // No exact tag: the first library language with the primary subtag.
    assert_eq!(shown_text(&db, "en-AU").await.bio.unwrap().text, "A British bio.");
}

/// A person with nothing kept in the shown language shows no bio and no
/// links.
#[tokio::test]
async fn a_person_with_no_text_in_the_shown_language_shows_none() {
    let (db, _tmp) = seeded().await;
    set_languages(&db, &["de", "en"]).await;
    test_records(&db).edit_person(PERSON, edit_with(vec![english_bio()])).await.unwrap();

    let shown = shown_text(&db, "de").await;

    assert!(shown.bio.is_none() && shown.links.is_none());
}

/// The person [`seeded`] gives an English library and a link to a Discogs
/// record.
async fn seeded_linking_discogs() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .catalog_ids(PERSON, Some("510001"), None)
        .write(&test_records(&db))
        .await;
    set_languages(&db, &["en"]).await;
    (db, tmp)
}

async fn keep_picture_from(db: &Store, origin: &str) {
    test_records(db)
        .keep_person_picture(PERSON, b"picture".to_vec(), Some(origin.to_string()))
        .await
        .unwrap();
}

async fn head_page(db: &Store) -> Option<String> {
    shown_text(db, "en").await.discogs_page.map(String::from)
}

const DISCOGS_PAGE: &str = "https://www.discogs.com/artist/510001";

#[tokio::test]
async fn a_discogs_bio_names_the_discogs_page() {
    let (db, _tmp) = seeded_linking_discogs().await;
    let mut bio = english_bio();
    bio.bio = bio_edit("A Discogs bio.", bae_records::PersonSource::Discogs);
    test_records(&db).edit_person(PERSON, edit_with(vec![bio])).await.unwrap();

    assert_eq!(head_page(&db).await.as_deref(), Some(DISCOGS_PAGE));
}

#[tokio::test]
async fn a_discogs_picture_beside_a_wikipedia_bio_names_the_discogs_page() {
    let (db, _tmp) = seeded_linking_discogs().await;
    test_records(&db).edit_person(PERSON, edit_with(vec![english_bio()])).await.unwrap();
    keep_picture_from(&db, "https://i.discogs.com/p.jpg").await;

    assert_eq!(head_page(&db).await.as_deref(), Some(DISCOGS_PAGE));
}

#[tokio::test]
async fn a_discogs_picture_and_no_text_name_the_discogs_page() {
    let (db, _tmp) = seeded_linking_discogs().await;
    keep_picture_from(&db, "https://i.discogs.com/p.jpg").await;

    assert_eq!(head_page(&db).await.as_deref(), Some(DISCOGS_PAGE));
}

#[tokio::test]
async fn a_person_with_nothing_from_discogs_names_no_discogs_page() {
    let (db, _tmp) = seeded_linking_discogs().await;
    test_records(&db).edit_person(PERSON, edit_with(vec![english_bio()])).await.unwrap();
    keep_picture_from(&db, "https://upload.wikimedia.org/p.jpg").await;

    assert_eq!(head_page(&db).await, None);
}

#[tokio::test]
async fn the_editor_names_the_linked_discogs_record_page() {
    let (db, _tmp) = seeded_linking_discogs().await;
    let (unlinked, _other_tmp) = seeded().await;
    set_languages(&unlinked, &["en"]).await;

    let page = text_for(&db, PERSON, None).await.unwrap().discogs_page;
    assert_eq!(page.map(String::from).as_deref(), Some(DISCOGS_PAGE));
    assert!(text_for(&unlinked, PERSON, None).await.unwrap().discogs_page.is_none());
}
