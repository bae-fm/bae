use super::test_export::{import_then_strand_in_cloud, ExportFixture};
use std::sync::Arc;

/// A row that appears while a track's save runs shows how far it has got: a
/// watch taken then has the save's share, which goes as the save ends.
#[tokio::test]
async fn a_watch_taken_during_a_tracks_save_has_its_share() {
    bae_util::test_logs::install();
    let f = ExportFixture::new().await;
    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    let flac = bae_import::test_fixtures::tagged_flac_bytes("Track One");
    f.temp.write(album_dir.join("01.flac"), &flac);
    let (release_id, _) = import_then_strand_in_cloud(&f, &album_dir).await;
    let tracks = f.library.records().get_tracks_for_release(&release_id).await.unwrap();
    let track_id = tracks[0].id.clone();
    let transfers = f.library.transfers();
    // Each read of storage takes one permit, so the save waits at its first.
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    f.cloud.gate_reads(gate.clone()).await;

    let out = f.temp.path().join("one.flac");
    let mut saves = transfers.watch_track_saves();
    let watching = async {
        while !saves.shares().contains_key(&track_id) {
            saves.changed().await.unwrap();
        }
        assert_eq!(transfers.watch_track_saves().shares().get(&track_id), Some(&0.0));
        gate.add_permits(100);
    };
    let (saved, ()) = tokio::join!(transfers.save_track(&track_id, &out, "flac"), watching);

    saved.expect("the track saves");
    assert!(transfers.watch_track_saves().shares().is_empty());
}
