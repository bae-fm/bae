//! A run of both updates, each in a process of its own.

use crate::common::Test;
use bae_catalog_job::{CatalogName, Failed, Log};
use std::io::Write as _;
use tokio::process::Command;

/// Run `musicbrainz` and `discogs` as shell scripts in the updates' place.
async fn run(test: &Test, musicbrainz: &str, discogs: &str) {
    let log = Log::default();
    writeln!(log.clone(), "the run's own line").unwrap();
    let script = |catalog| {
        let mut command = Command::new("sh");
        command.arg("-c").arg(match catalog {
            CatalogName::MusicBrainz => musicbrainz,
            CatalogName::Discogs => discogs,
        });
        command
    };
    let work = &test.config.work;
    bae_catalog_job::run(&test.worker(), test.job_clock.as_ref(), &log, work, script)
        .await
        .unwrap();
}

fn ended(test: &Test) -> Vec<Vec<Failed>> {
    test.cloud.ended.lock().unwrap().clone()
}

#[tokio::test]
async fn a_run_keeps_what_its_updates_log_and_ends_with_no_failure() {
    let test = Test::start().await;

    run(&test, "echo first", "echo second").await;

    assert_eq!(*test.cloud.log.lock().unwrap(), "the run's own line\nfirst\nsecond\n");
    assert_eq!(ended(&test), [vec![]]);
}

#[tokio::test]
async fn a_run_ends_once_with_what_each_update_said_of_its_failure() {
    let test = Test::start().await;

    run(&test, "echo one is wrong >&2; exit 1", "echo two is wrong >&2; exit 1").await;

    let failed = |title: &str, text: &str| Failed { title: title.into(), text: text.into() };
    assert_eq!(
        ended(&test),
        [vec![
            failed("The update of MusicBrainz failed", "one is wrong"),
            failed("The update of Discogs failed", "two is wrong"),
        ]]
    );
}

#[tokio::test]
async fn an_update_that_the_system_ends_is_a_failure_and_the_next_goes_on() {
    let test = Test::start().await;

    let left = test.config.work.join("musicbrainz");
    std::fs::create_dir_all(&left).unwrap();
    std::fs::write(left.join("dump"), "what the ended update left").unwrap();

    let next = format!("test ! -e '{}' && echo second", left.display());
    run(&test, "echo out of memory >&2; kill -9 $$", &next).await;

    let ended = ended(&test);
    assert_eq!(ended.len(), 1);
    assert_eq!(ended[0].len(), 1, "{ended:?}");
    assert_eq!(ended[0][0].title, "The update of MusicBrainz failed");
    let text = &ended[0][0].text;
    assert!(text.contains("signal: 9") && text.contains("out of memory"), "{ended:?}");
    assert!(text.contains("The service is on the version it had or on the new one"), "{ended:?}");
    assert!(test.cloud.log.lock().unwrap().contains("second"));
}
