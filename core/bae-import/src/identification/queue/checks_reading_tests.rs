//! The pictures of a folder that bae has read and no longer has a reading of:
//! a run answers without them, and the check of its answer reads them.

use super::*;

/// A folder with a CUE sheet, whose pictures a check read and found nothing
/// on. A decision about the sheet then clears the stored signals, and the
/// reader from there on reads [`CODE`], behind the returned gate.
async fn read_and_then_cleared(fixture: &Fixture) -> (PathBuf, gate::Gate) {
    let (open, _entered) = hold_pictures(&fixture.import, &[], &[]);
    open.open();
    let dir = fixture.pictured_candidate("Held Album");
    fixture.temp.write(
        dir.join("Disc.cue"),
        "FILE \"02 Test Track 2.flac\" WAVE\n  TRACK 01 AUDIO\n    INDEX 01 00:00:00\n",
    );
    route_catalogs(fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.set_identify_automatically(false).await;
    fixture.scan(1).await;
    fixture.start_explicit_lookup(&dir).await;
    first_answer(fixture, &dir).await;
    finish(fixture).await;
    assert!(pictures_read(fixture, &dir).await);
    assert_eq!(picked(fixture, &dir).await.as_deref(), Some("mb-title"));

    let (held, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let key = crate::CandidateKey::folder(&dir);
    let place = crate::folder_scanner::SheetPlace::Ignored;
    fixture.import.set_sheet_place(key, "Disc.cue".to_string(), place).await.unwrap();
    assert!(!pictures_read(fixture, &dir).await, "the signals that had them are gone");
    (dir, held)
}

/// Identify again waits for no picture: it answers while the reader holds its
/// answer back, and the check then reads the pictures and decides again.
#[tokio::test(flavor = "multi_thread")]
async fn identify_again_answers_before_the_pictures_whose_reading_is_gone() {
    let fixture = Fixture::new("check-reading-gone").await;
    let (dir, gate) = read_and_then_cleared(&fixture).await;

    fixture.start_explicit_lookup(&dir).await;
    first_answer(&fixture, &dir).await;
    assert!(owed(&fixture, &fixture.content_hash(&dir)).await);
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));

    gate.open();
    finish(&fixture).await;

    assert!(pictures_read(&fixture, &dir).await);
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-barcode"));
}

/// An edit ends the check before the check has read the pictures, so the
/// signals stored beside the answer are no reading of them: Identify again owes
/// a check again, which reads them.
#[tokio::test(flavor = "multi_thread")]
async fn identify_again_after_an_edit_owes_the_reading_again() {
    let fixture = Fixture::new("check-reading-gone-edit").await;
    let (dir, gate) = read_and_then_cleared(&fixture).await;
    let hash = fixture.content_hash(&dir);
    fixture.start_explicit_lookup(&dir).await;
    first_answer(&fixture, &dir).await;

    edit_title(&fixture, &dir, "Edited Title").await;
    assert!(!owed(&fixture, &hash).await);
    fixture.start_explicit_lookup(&dir).await;
    fixture
        .await_state(&dir, |row| row.metadata_author == crate::MetadataAuthor::Identification)
        .await;
    assert!(owed(&fixture, &hash).await);

    gate.open();
    finish(&fixture).await;

    assert!(pictures_read(&fixture, &dir).await);
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-barcode"));
}
