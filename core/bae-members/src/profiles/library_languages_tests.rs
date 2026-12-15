use crate::profiles::{LibraryLanguageError, LibraryLanguageName};
use crate::Profiles;

async fn profiles() -> (Profiles, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    (Profiles::new(db, coven::FileBudget::for_test()), temp)
}

/// A library starts with English, which its first write sets.
#[tokio::test]
async fn a_new_library_has_english() {
    let (profiles, _temp) = profiles().await;

    assert_eq!(profiles.library_languages().await.unwrap(), ["en"]);
}

/// Each language comes with its name in its own language.
#[test]
fn each_language_is_named_in_itself() {
    let names: Vec<_> = ["sv", "en"]
        .into_iter()
        .map(|tag| LibraryLanguageName::of(tag.to_string()).unwrap().name)
        .collect();

    assert_eq!(names, ["Svenska", "English"]);
}

/// An admin's write replaces the whole list, in the order given.
#[tokio::test]
async fn an_admin_sets_the_languages_in_order() {
    let (profiles, _temp) = profiles().await;

    profiles.set_library_languages(vec!["ru".into(), "en".into(), "de".into()]).await.unwrap();
    assert_eq!(profiles.library_languages().await.unwrap(), ["ru", "en", "de"]);

    profiles.set_library_languages(vec!["de".into()]).await.unwrap();
    assert_eq!(profiles.library_languages().await.unwrap(), ["de"]);
}

/// A tag is kept in its canonical form, and a list with no language or with
/// one language twice is refused.
#[tokio::test]
async fn the_list_has_each_language_once_and_at_least_one() {
    let (profiles, _temp) = profiles().await;

    profiles.set_library_languages(vec!["PT-br".into()]).await.unwrap();
    assert_eq!(profiles.library_languages().await.unwrap(), ["pt-BR"]);

    assert!(matches!(
        profiles.set_library_languages(vec![]).await,
        Err(LibraryLanguageError::Empty)
    ));
    assert!(matches!(
        profiles.set_library_languages(vec!["en".into(), "EN".into()]).await,
        Err(LibraryLanguageError::Tags(bae_util::name_key::TagListError::Repeated(_)))
    ));
    assert!(matches!(
        profiles.set_library_languages(vec!["not a tag".into()]).await,
        Err(LibraryLanguageError::Tags(bae_util::name_key::TagListError::Invalid(_)))
    ));
}
