use crate::people::{LibraryLanguageError, LibraryLanguagesSettings};
use crate::People;
use bae_util::test_channels::HANG_GUARD;

async fn next_languages(
    query: &mut coven::LiveQuery<LibraryLanguagesSettings, bae_store::DbError>,
) -> LibraryLanguagesSettings {
    tokio::time::timeout(HANG_GUARD, query.next_inline())
        .await
        .expect("the query delivers")
        .expect("the query stays open")
        .expect("the query reads")
}

fn codes(settings: &LibraryLanguagesSettings) -> Vec<&str> {
    settings.languages.iter().map(|language| language.tag.as_str()).collect()
}

/// A library starts with English, which its first write sets.
#[tokio::test]
async fn a_new_library_has_english() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let people = People::new(db, coven::FileBudget::for_test());
    let mut languages = people.subscribe_library_languages();

    let settings = next_languages(&mut languages).await;

    assert_eq!(codes(&settings), ["en"]);
    assert!(settings.can_change);
}

/// Each language comes with its name in its own language.
#[tokio::test]
async fn each_language_is_named_in_itself() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let people = People::new(db, coven::FileBudget::for_test());
    let mut languages = people.subscribe_library_languages();
    next_languages(&mut languages).await;

    people.set_library_languages(vec!["sv".into(), "en".into()]).await.unwrap();

    let names: Vec<_> = next_languages(&mut languages)
        .await
        .languages
        .into_iter()
        .map(|language| language.name)
        .collect();
    assert_eq!(names, ["Svenska", "English"]);
}

/// An admin's write replaces the whole list, in the order given.
#[tokio::test]
async fn an_admin_sets_the_languages_in_order() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let people = People::new(db, coven::FileBudget::for_test());
    let mut languages = people.subscribe_library_languages();
    next_languages(&mut languages).await;

    people.set_library_languages(vec!["ru".into(), "en".into(), "de".into()]).await.unwrap();
    assert_eq!(codes(&next_languages(&mut languages).await), ["ru", "en", "de"]);

    people.set_library_languages(vec!["de".into()]).await.unwrap();
    assert_eq!(codes(&next_languages(&mut languages).await), ["de"]);
}

/// A tag is kept in its canonical form, and a list with no language or with
/// one language twice is refused.
#[tokio::test]
async fn the_list_has_each_language_once_and_at_least_one() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let people = People::new(db, coven::FileBudget::for_test());
    let mut languages = people.subscribe_library_languages();
    next_languages(&mut languages).await;

    people.set_library_languages(vec!["PT-br".into()]).await.unwrap();
    assert_eq!(codes(&next_languages(&mut languages).await), ["pt-BR"]);

    assert!(matches!(people.set_library_languages(vec![]).await, Err(LibraryLanguageError::Empty)));
    assert!(matches!(
        people.set_library_languages(vec!["en".into(), "EN".into()]).await,
        Err(LibraryLanguageError::Tags(bae_util::name_key::TagListError::Repeated(_)))
    ));
    assert!(matches!(
        people.set_library_languages(vec!["not a tag".into()]).await,
        Err(LibraryLanguageError::Tags(bae_util::name_key::TagListError::Invalid(_)))
    ));
}

/// An editor's language control shows only while the library has a language
/// to switch to.
#[tokio::test]
async fn the_language_control_shows_from_two_languages() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let people = People::new(db, coven::FileBudget::for_test());
    let mut languages = people.subscribe_library_languages();
    assert!(!next_languages(&mut languages).await.shows_language_control);

    people.set_library_languages(vec!["en".into(), "sv".into()]).await.unwrap();
    assert!(next_languages(&mut languages).await.shows_language_control);

    people.set_library_languages(vec!["sv".into()]).await.unwrap();
    assert!(!next_languages(&mut languages).await.shows_language_control);
}
