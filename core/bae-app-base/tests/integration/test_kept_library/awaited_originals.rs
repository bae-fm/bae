//! A device's pins of albums whose originals the computer that keeps the
//! library can't read (§4.3).

use super::*;

/// The library on the keeping computer, whose first track's original the person
/// has moved away, and another device with its pin of the album waiting for that
/// original.
async fn a_waiting_pin() -> (Household, KeptDevice) {
    let household = Household::new().await;
    let laptop = household.other_device().await;
    household.music.rename(TRACKS[0], "elsewhere.flac");
    let pins = laptop.library.transfers();
    pins.enqueue_pins(vec![household.release.clone()]).await.unwrap();
    let waits = DownloadStep::Waiting(bae_transfers::AwaitedOriginal {
        file_name: TRACKS[0].to_string(),
        problem: coven::OriginalProblem::Missing,
        computer: computer_name(&household.computer).await,
    });
    let mut queue = pins.subscribe_downloads();
    query_matching(
        &mut queue,
        |downloads| matches!(downloads.as_slice(), [download] if download.step == waits),
    )
    .await;
    (household, laptop)
}

/// The pin says which file it waits for and why, and goes on by itself as the
/// app comes to the front once the file is back.
#[test]
fn a_pin_waits_for_a_missing_original_and_goes_on_once_it_is_back() {
    on_app_runtime(async {
        let (household, laptop) = a_waiting_pin().await;
        household.music.rename("elsewhere.flac", TRACKS[0]);
        laptop.comes_to_front();
        pinned(&laptop, &household.release).await;
        laptop.close().await;
        household.computer.close().await;
    });
}

/// A pin that coven tries again after it waited for an original counts on the
/// Activity panel's Pinning line while it downloads.
#[test]
fn a_pin_tried_again_after_it_waited_counts_in_its_batch() {
    on_app_runtime(async {
        let (household, laptop) = a_waiting_pin().await;
        household.music.rename("elsewhere.flac", TRACKS[0]);
        // The computer can open none of the files that the laptop asks for, so
        // the pin keeps running.
        let files = household.computer.device.library.files().clone();
        let places = files.lease(files.size()).await.unwrap();
        let asked = files.watch().lease_waits_from_now(1);
        laptop.comes_to_front();
        asked.await;

        let batch = laptop
            .library
            .store()
            .read(|sql| bae_views::download_batch_on(&sql, coven::DownloadKind::Pin))
            .await
            .unwrap();
        assert_eq!(batch, (0, 1));

        drop(places);
        pinned(&laptop, &household.release).await;
        laptop.close().await;
        household.computer.close().await;
    });
}
