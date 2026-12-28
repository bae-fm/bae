//! The read of a lacked page while it is open: a read that fails is tried again after a
//! wait, and a device with no network reads once it has one.

use super::*;
use crate::records::lacked_albums::tests::{
    seed_release, seed_release_group, seed_release_without_its_group, GROUP,
};
use crate::records::person_downloads::tests::{asked_about_one, Queued};
use bae_util::test_channels::HANG_GUARD;
use coven::Clock as _;

fn album() -> Option<LackedPage> {
    Some(LackedPage::Album(GROUP.to_string()))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_read_is_tried_again_after_a_wait() {
    let library = Queued::of_nobody().await;
    let (tell, mut asked) = mpsc::unbounded_channel();
    let downloads = library.start_downloads_telling(Some(tell)).await;
    let looked_at = downloads.looking_at_lacked_page();
    let begun = library.clock.sleeps_begun();

    // No source is reachable.
    looked_at.at(album());
    asked_about_one(&mut asked).await;
    let (_, ends) = tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(begun))
        .await
        .expect("the read waits");
    let failures = library.records.lacked_album_failures_for_test().await;
    assert_eq!(failures, [(GROUP.to_string(), "may_pass".to_string())]);
    assert!(asked.try_recv().is_err(), "the album was read again at once");

    seed_release(&library.fakes);
    library.clock.advance(ends - library.clock.elapsed());
    asked_about_one(&mut asked).await;
    library.records.a_lacked_album_kept_for_test().await;
    assert!(library.records.lacked_album_failures_for_test().await.is_empty());
    downloads.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_release_read_in_part_is_not_kept_and_is_read_again() {
    let library = Queued::of_nobody().await;
    seed_release_without_its_group(&library.fakes);
    let (tell, mut asked) = mpsc::unbounded_channel();
    let downloads = library.start_downloads_telling(Some(tell)).await;
    let looked_at = downloads.looking_at_lacked_page();
    let begun = library.clock.sleeps_begun();

    looked_at.at(album());
    asked_about_one(&mut asked).await;
    let (_, ends) = tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(begun))
        .await
        .expect("the read waits");
    assert!(!library.records.lacked_album_kept(GROUP).await.unwrap());
    let failures = library.records.lacked_album_failures_for_test().await;
    assert_eq!(failures, [(GROUP.to_string(), "may_pass".to_string())]);

    seed_release_group(&library.fakes);
    library.clock.advance(ends - library.clock.elapsed());
    asked_about_one(&mut asked).await;
    library.records.a_lacked_album_kept_for_test().await;
    downloads.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_release_whose_group_cannot_be_read_is_kept() {
    let library = Queued::of_nobody().await;
    seed_release_without_its_group(&library.fakes);
    library.fakes.seed_musicbrainz_release_group(GROUP, "{".to_string());
    let downloads = library.start_downloads_telling(None).await;
    let looked_at = downloads.looking_at_lacked_page();

    looked_at.at(album());

    library.records.a_lacked_album_kept_for_test().await;
    downloads.close().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_with_no_network_reads_once_it_has_one() {
    let library = Queued::of_nobody().await;
    seed_release(&library.fakes);
    library.installation.lose_network();
    let (tell, mut asked) = mpsc::unbounded_channel();
    let downloads = library.start_downloads_telling(Some(tell)).await;
    let looked_at = downloads.looking_at_lacked_page();
    let begun = library.clock.sleeps_begun();

    looked_at.at(album());
    tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(begun))
        .await
        .expect("the read waits");
    assert!(asked.try_recv().is_err(), "the album was read with no network");

    library.installation.join_network(false);
    asked_about_one(&mut asked).await;
    library.records.a_lacked_album_kept_for_test().await;
    downloads.close().await;
}
