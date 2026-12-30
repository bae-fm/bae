//! An update of one catalog while requests run, and an update that fails.

mod common;

use bae_catalog_job::{CatalogName, Outcome, GRACE};
use common::{mbid, Kind, MusicBrainzData, Test, COPY, PRIMARY};
use std::sync::atomic::Ordering;
use std::sync::Mutex;

const RELEASE: &str = r#"<release id="1"><artists><artist><id>1</id><name>Artist</name></artist></artists><title>Discogs Title</title><released>2000</released></release>"#;

/// One release named `edition`, as its title and its track's.
fn edition(edition: &str) -> MusicBrainzData {
    let mut data = MusicBrainzData::default();
    data.kinds();
    data.artist(1, edition);
    data.label(1, "Label Records");
    data.release(1, edition, 1, 1, "");
    data.disc(1, 1, 1, "abcdefghijklmnopqrstuvwxy12-");
    data
}

/// The release's title and its artist's name, which one version states alike.
async fn title_and_artist(test: &Test) -> (String, String) {
    let path = format!("/ws/2/release/{}", mbid(Kind::Release, 1));
    let (status, _, body) = test.ask(&path).await;
    assert_eq!(status, 200, "{body}");
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    (text(&body["title"]), text(&body["artist-credit"][0]["name"]))
}

fn pointer(test: &Test, catalog: &str) -> Vec<u8> {
    let key = (PRIMARY.to_string(), format!("v1/{catalog}/current"));
    test.cloud.objects.lock().unwrap()[&key].clone()
}

#[tokio::test]
async fn an_update_switches_a_running_worker_to_a_whole_new_version() {
    let test = Test::start().await;
    test.publish_musicbrainz(&edition("First")).await;
    test.publish_discogs("", RELEASE).await;
    // The Worker has read the first version's pointer and indexes.
    assert_eq!(title_and_artist(&test).await, ("First".into(), "First".into()));
    let discogs = pointer(&test, "discogs");

    let second = test.dump_folder("20260201-000000");
    edition("Second").write(&second);
    let while_waiting = Mutex::new(Vec::new());
    // The job waits before it removes the version it switched from. A request
    // during the wait is answered from the version its pointer named.
    let outcome = test
        .update_waiting(CatalogName::MusicBrainz, &second, |time| {
            let (test, seen) = (&test, &while_waiting);
            async move {
                assert!(time <= GRACE);
                seen.lock().unwrap().push(title_and_artist(test).await);
                // The Worker's pointer is old after the wait.
                test.cloud.now_ms.fetch_add(time.as_millis() as u64, Ordering::SeqCst);
            }
        })
        .await
        .unwrap();

    assert!(matches!(outcome, Outcome::Switched(version) if version.starts_with("20260201")));
    assert_eq!(*while_waiting.lock().unwrap(), [("First".to_string(), "First".to_string())]);
    assert_eq!(title_and_artist(&test).await, ("Second".into(), "Second".into()));
    assert_eq!(pointer(&test, "discogs"), discogs);
    let (status, _, _) = test.ask("/releases/1").await;
    assert_eq!(status, 200);
    // The first version is gone from each copy.
    for bucket in [PRIMARY, COPY] {
        let keys = test.keys(bucket, "v1/musicbrainz/");
        assert!(keys.iter().all(|key| !key.contains("20260101")), "{keys:?}");
    }
    assert_eq!(test.reports(), "");
}

#[tokio::test]
async fn a_failed_update_leaves_the_service_as_it_was_and_is_reported_once() {
    let mut test = Test::start().await;
    test.publish_musicbrainz(&edition("First")).await;
    let before: Vec<String> =
        test.keys(PRIMARY, "").into_iter().chain(test.keys(COPY, "")).collect();
    // The new version lacks a release the job looks up.
    test.config.known.insert("musicbrainz".to_string(), vec![mbid(Kind::Release, 2)]);
    let second = test.dump_folder("20260201-000000");
    edition("Second").write(&second);

    for _ in 0..2 {
        assert!(test.update(CatalogName::MusicBrainz, &second).await.is_err());
    }

    let after: Vec<String> =
        test.keys(PRIMARY, "").into_iter().chain(test.keys(COPY, "")).collect();
    assert_eq!(after, before);
    assert_eq!(title_and_artist(&test).await, ("First".into(), "First".into()));
    assert_eq!(test.reports().matches("--title").count(), 1, "{}", test.reports());
    assert!(!test.config.work.join("musicbrainz").exists());
}

#[tokio::test]
async fn a_run_after_one_that_was_killed_removes_what_it_left() {
    let test = Test::start().await;
    test.publish_musicbrainz(&edition("First")).await;
    // What a job killed while it uploaded leaves.
    let left = (COPY.to_string(), "v1/musicbrainz/20251231-at-1/documents.0".to_string());
    test.cloud.objects.lock().unwrap().insert(left, b"part".to_vec());

    let second = test.dump_folder("20260201-000000");
    edition("Second").write(&second);
    test.update(CatalogName::MusicBrainz, &second).await.unwrap();

    assert_eq!(test.keys(COPY, "v1/musicbrainz/20251231"), Vec::<String>::new());
}
