//! The file the serving preferences are in.

use super::*;
use bae_util::test_files::TestFolder;

const FILE: &str = "library/serving.json";

fn file(directory: &TestFolder) -> PreferencesFile {
    PreferencesFile::new(directory.join(FILE), Diagnostics::noop())
}

/// Check that preferences with the external address `external` read back as
/// they were written.
async fn reads_back(external: Option<&str>) {
    let directory = TestFolder::new();
    let chosen = ServingPreferences {
        network: ServedNetwork::Interface("en0".into()),
        port: 4700,
        external: external.map(|text| text.parse().unwrap()),
        relay: true,
    };
    file(&directory).write(chosen.clone()).await.unwrap();
    assert_eq!(file(&directory).read().await.unwrap(), chosen);
}

#[tokio::test]
async fn no_external_address_reads_back() {
    reads_back(None).await;
}

#[tokio::test]
async fn a_host_name_reads_back() {
    reads_back(Some("music.example.com")).await;
}

#[tokio::test]
async fn an_address_with_a_port_reads_back() {
    reads_back(Some("[2001:db8::5]:4700")).await;
}

/// The first write gives the defaults, and a second leaves what the person
/// chose since.
#[tokio::test]
async fn the_defaults_are_written_once() {
    let directory = TestFolder::new();
    let file = file(&directory);
    assert!(file.write_first().await.unwrap());
    assert_eq!(file.read().await.unwrap(), ServingPreferences::default());
    let chosen = ServingPreferences { port: 4700, ..ServingPreferences::default() };
    file.write(chosen.clone()).await.unwrap();
    assert!(!file.write_first().await.unwrap());
    assert_eq!(file.read().await.unwrap(), chosen);
}

/// A file that is gone is a failure to read, and a change starts from the
/// defaults.
#[tokio::test]
async fn a_file_that_is_gone_says_so() {
    let directory = TestFolder::new();
    let file = file(&directory);
    assert!(matches!(
        file.read().await,
        Err(ServingPreferencesError::File { error, .. })
            if error.kind() == std::io::ErrorKind::NotFound
    ));
    assert_eq!(file.read_unless_lost().await.unwrap(), ServingPreferences::default());
}

/// Check that a file with `text` is a failure to read, which a setup leaves as
/// it is and a change replaces.
async fn says_it_is_damaged(text: &str) {
    let directory = TestFolder::new();
    directory.write(FILE, text);
    let file = file(&directory);
    assert!(matches!(file.read().await, Err(ServingPreferencesError::Unreadable { .. })));
    file.write_first().await.unwrap_err();
    assert_eq!(directory.read_text(FILE), text);
    assert_eq!(file.read_unless_lost().await.unwrap(), ServingPreferences::default());
}

#[tokio::test]
async fn a_file_cut_short_says_so() {
    says_it_is_damaged("{").await;
}

#[tokio::test]
async fn port_0_says_so() {
    says_it_is_damaged(r#"{"network":"Every","port":0,"external":null}"#).await;
}

#[tokio::test]
async fn an_external_address_that_is_none_says_so() {
    says_it_is_damaged(r#"{"network":"Every","port":4610,"external":"no address"}"#).await;
}

/// A file that can't be read now may still have what the person chose, so a
/// change fails and leaves it.
#[tokio::test]
async fn a_file_that_cannot_be_read_now_is_not_replaced() {
    let directory = TestFolder::new();
    directory.create_folder(FILE);
    let error = file(&directory).read_unless_lost().await.unwrap_err();
    assert!(matches!(error, ServingPreferencesError::File { .. }), "{error:?}");
}
