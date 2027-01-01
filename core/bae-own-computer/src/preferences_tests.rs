//! The file the serving preferences are in.

use super::*;

fn file(directory: &tempfile::TempDir) -> PreferencesFile {
    PreferencesFile::new(directory.path().join("library/serving.json"), Diagnostics::noop())
}

fn on_disk(directory: &tempfile::TempDir, text: &str) {
    std::fs::create_dir_all(directory.path().join("library")).unwrap();
    std::fs::write(directory.path().join("library/serving.json"), text).unwrap();
}

#[tokio::test]
async fn what_a_person_chose_reads_back() {
    let directory = tempfile::tempdir().unwrap();
    for external in [None, Some("music.example.com"), Some("[2001:db8::5]:4700")] {
        let chosen = ServingPreferences {
            network: ServedNetwork::Interface("en0".into()),
            port: 4700,
            external: external.map(|text| text.parse().unwrap()),
        };
        file(&directory).write(chosen.clone()).await.unwrap();
        assert_eq!(file(&directory).read().await.unwrap(), chosen);
    }
}

/// The first write gives the defaults, and a second leaves what the person
/// chose since.
#[tokio::test]
async fn the_defaults_are_written_once() {
    let directory = tempfile::tempdir().unwrap();
    let file = file(&directory);
    assert!(file.write_first().await.unwrap());
    assert_eq!(file.read().await.unwrap(), ServingPreferences::default());
    let chosen = ServingPreferences { port: 4700, ..ServingPreferences::default() };
    file.write(chosen.clone()).await.unwrap();
    assert!(!file.write_first().await.unwrap());
    assert_eq!(file.read().await.unwrap(), chosen);
}

/// A file that lost what it had is a failure, never the defaults.
#[tokio::test]
async fn preferences_that_cannot_be_read_say_so() {
    let directory = tempfile::tempdir().unwrap();
    let file = file(&directory);
    assert!(matches!(
        file.read().await,
        Err(ServingPreferencesError::File { error, .. })
            if error.kind() == std::io::ErrorKind::NotFound
    ));
    for damaged in [
        "{",
        r#"{"network":"Every","port":0,"external":null}"#,
        r#"{"network":"Every","port":4610,"external":"no address"}"#,
    ] {
        on_disk(&directory, damaged);
        assert!(matches!(file.read().await, Err(ServingPreferencesError::Unreadable { .. })));
        file.write_first().await.unwrap_err();
    }
}
