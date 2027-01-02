//! The checks of stored answers against their folders' pictures: what a first
//! answer shows, how a check changes it, and what ends one.

use super::*;
use crate::extraction::{ArtworkAnalysis, ArtworkAnalyzer, ArtworkUnreadable};
use crate::identification::tests::*;
use bae_catalogs::test_releases::{mb_barcode_search_json_placed, mb_release_json, mb_search_json};
use bae_identify::signals::ArtworkScan;
use bae_identify::LookupChoiceEdit;
use bae_import_base::test_fixtures::gate;
use bae_util::test_channels::{next_matching, HANG_GUARD};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::Arc;

#[path = "checks_cover_tests.rs"]
mod covers;
#[path = "checks_lookups_tests.rs"]
mod lookups;
#[path = "checks_reading_tests.rs"]
mod readings;

/// The barcode the pictures print.
const CODE: &str = PAIRED_BARCODE;

/// Reads the same barcodes and lines off every picture, and reads the pictures
/// of the folders named `Held…` only once the gate opens.
struct Pictures {
    held: gate::Held,
    barcodes: Vec<String>,
    lines: Vec<String>,
}

impl ArtworkAnalyzer for Pictures {
    fn analyze(&self, image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable> {
        if image.windows(4).any(|bytes| bytes == b"Held") {
            self.held.pass();
        }
        Ok(ArtworkAnalysis { barcodes: self.barcodes.clone(), text_lines: self.lines.clone() })
    }
}

/// Give the folder `dir` a cover that an import can read, naming the folder
/// as [`Fixture::pictured_candidate`]'s picture does. The folders of one test
/// need names of different lengths: with covers of one size, two folders
/// written within one tick of the file system's clock would be one release.
fn readable_cover(fixture: &Fixture, dir: &Path) {
    let name = dir.file_name().expect("a named folder").as_encoded_bytes();
    write_picture(fixture, &dir.join("cover.jpg"), name);
}

/// Write a picture at `path` that an import can read, ending in `name`.
fn write_picture(fixture: &Fixture, path: &Path, name: &[u8]) {
    let mut picture = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(16, 16)
        .write_to(&mut picture, image::ImageFormat::Jpeg)
        .expect("the test cover encodes");
    let mut picture = picture.into_inner();
    picture.extend_from_slice(name);
    fixture.temp.write(path, picture);
}

/// Register [`Pictures`] behind a closed gate, with a report of each held
/// picture reaching it.
fn hold_pictures(
    import: &ImportServiceHandle,
    barcodes: &[&str],
    lines: &[&str],
) -> (gate::Gate, Receiver<()>) {
    let (gate, held, entered) = gate::closed();
    import.register_artwork_analyzer(Arc::new(Pictures {
        held,
        barcodes: barcodes.iter().map(|code| code.to_string()).collect(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
    }));
    (gate, entered)
}

/// The catalogs: a title search finds `mb-title`, and a search for the
/// pictures' barcode finds `by_barcode`, each release in its country.
fn route_catalogs(fixture: &Fixture, dir: &Path, by_barcode: &[(&str, &str)]) {
    let probed = fixture.probed_total_ms(dir);
    let found: Vec<_> =
        by_barcode.iter().map(|(release, country)| (*release, "rg-code", CODE, *country)).collect();
    fixture.provider.route(CODE, 200, mb_barcode_search_json_placed(&found));
    fixture.provider.route("/release?", 200, mb_search_json("mb-title", "rg-title"));
    let releases = std::iter::once(("mb-title", "rg-title"))
        .chain(by_barcode.iter().map(|(release, _)| (*release, "rg-code")));
    for (release, group) in releases {
        fixture.provider.route(
            &format!("/release/{release}?"),
            200,
            mb_release_json(release, group, &[probed, 0]),
        );
    }
}

/// Start the queue and wait for the first answer of `dir`.
async fn first_answer(fixture: &Fixture, dir: &Path) {
    fixture.identification();
    fixture.await_identified_row(dir).await;
}

/// Wait until the queue is empty and no run or check is left.
async fn finish(fixture: &Fixture) {
    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue drains");
}

/// What the pane of `key` reads of its identification now.
async fn pane(
    fixture: &Fixture,
    key: &crate::CandidateKey,
) -> bae_import_base::candidate_standing::CandidateRuntimeView {
    live_until(&mut fixture.context.tables.subscribe_candidate_runtime(key), |_| true).await
}

/// The release `dir` is linked to.
async fn picked(fixture: &Fixture, dir: &Path) -> Option<String> {
    let link = fixture.stored_for(dir).await.expect("the candidate has a row").release_link?;
    link.pressing().map(|pressing| pressing.record.key().to_string())
}

/// Whether a check is owed for the files at `dir`.
async fn owed(fixture: &Fixture, hash: &str) -> bool {
    fixture.tables().load_picture_check(hash).await.unwrap().is_some()
}

async fn pictures_read(fixture: &Fixture, dir: &Path) -> bool {
    fixture.tables().pictures_read(&fixture.content_hash(dir)).await.unwrap()
}

/// The draft, its provenance and its cover as stored, with their revision.
async fn stored_draft(fixture: &Fixture, dir: &Path) -> (crate::CandidateMetadataDraft, u64) {
    let preparation = crate::tables::preparations::stored_preparation(
        &fixture.context.tables,
        &fixture.content_hash(dir),
    )
    .await
    .unwrap()
    .expect("the candidate is prepared");
    (preparation.metadata, preparation.metadata_revision)
}

async fn edit_title(fixture: &Fixture, dir: &Path, title: &str) {
    fixture
        .import
        .set_candidate_edit_field(
            &crate::CandidateKey::folder(dir),
            crate::DraftFieldEdit::Text {
                field: crate::CandidateEditField::AlbumTitle,
                value: title.to_string(),
            },
        )
        .await
        .unwrap();
}

async fn change_lookups(fixture: &Fixture, dir: &Path, edit: LookupChoiceEdit) {
    fixture
        .identification()
        .pane_edit_lookup_choices(crate::CandidateKey::folder(dir), edit)
        .await
        .unwrap();
}

/// A held picture delays no answer: each folder shows its match and gives its
/// place to the next, and nothing shows that a check is to come, also while
/// MusicBrainz keeps a check's lookup waiting. Cancel all leaves the checks.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_takes_no_place_and_shows_nowhere() {
    let fixture = Fixture::new("check-shows-nowhere").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    // One more than the queue matches at once.
    // Names of different lengths, so that no two covers are the same size.
    let dirs: Vec<PathBuf> =
        (1..=5).map(|n| fixture.pictured_candidate(&format!("Held {}", "I".repeat(n)))).collect();
    let keys: Vec<_> = dirs.iter().map(|dir| crate::CandidateKey::folder(dir)).collect();
    route_catalogs(&fixture, &dirs[0], &[("mb-barcode", "DE")]);
    fixture.scan(5).await;
    let mut counts = fixture.import.every_identification_count_for_test();
    for dir in &dirs {
        first_answer(&fixture, dir).await;
    }
    next_matching(&mut counts, HANG_GUARD, |count| (count == (0, 0)).then_some(()))
        .await
        .expect("the count of the first answers ends");
    for dir in &dirs {
        assert!(owed(&fixture, &fixture.content_hash(dir)).await);
        assert_eq!(picked(&fixture, dir).await.as_deref(), Some("mb-title"));
    }

    let mut rows = Vec::new();
    let mut panes = Vec::new();
    for key in &keys {
        rows.push(queue_item(&fixture, key).await);
        panes.push(pane(&fixture, key).await);
    }

    // MusicBrainz turns everyone away as the checks ask it about the barcode.
    let refused = "x-ratelimit-zone: global\r\nretry-after: 1\r\n";
    fixture.provider.reroute_with_headers(CODE, 503, refused);
    fixture.provider.hold(CODE);
    gate.open();
    fixture.provider.wait_for_request(CODE, 1).await;
    fixture.provider.let_one_through();
    fixture.provider.wait_for_request(CODE, 2).await;
    for (key, (row, before)) in keys.iter().zip(rows.iter().zip(&panes)) {
        assert_eq!(&queue_item(&fixture, key).await, row);
        let shown = pane(&fixture, key).await;
        assert!(!shown.musicbrainz_busy);
        assert_eq!(&shown, before);
    }
    fixture.identification().cancel_all().await.unwrap();
    let found = mb_barcode_search_json_placed(&[("mb-barcode", "rg-code", CODE, "DE")]);
    fixture.provider.reroute(CODE, 200, found);
    fixture.provider.release();
    finish(&fixture).await;

    for dir in &dirs {
        assert_eq!(picked(&fixture, dir).await.as_deref(), Some("mb-barcode"));
        assert!(!owed(&fixture, &fixture.content_hash(dir)).await);
    }
    assert!(counts.try_recv().is_err(), "a check moves no identification count");
}

/// A barcode that only the pictures have changes the match.
#[tokio::test(flavor = "multi_thread")]
async fn a_barcode_in_a_picture_changes_the_match() {
    let fixture = Fixture::new("check-changes-match").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));
    assert!(!pictures_read(&fixture, &dir).await);

    gate.open();
    finish(&fixture).await;

    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-barcode"));
    assert!(pictures_read(&fixture, &dir).await);
}

/// Several matches leave no pick: the draft, its author and its link go back to
/// what the folder had before the first answer's.
async fn several_matches_give_back(typed: Option<&str>) {
    let fixture = Fixture::new("check-several").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE"), ("mb-other", "GB")]);
    fixture.set_identify_automatically(false).await;
    fixture.scan(1).await;
    if let Some(title) = typed {
        edit_title(&fixture, &dir, title).await;
    }
    let before = stored_draft(&fixture, &dir).await.0;
    let author = fixture.stored_for(&dir).await.unwrap().metadata_author;
    fixture.start_explicit_lookup(&dir).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));

    gate.open();
    finish(&fixture).await;

    assert_eq!(picked(&fixture, &dir).await, None);
    assert_eq!(stored_draft(&fixture, &dir).await.0, before);
    assert_eq!(fixture.stored_for(&dir).await.unwrap().metadata_author, author);
}

#[tokio::test(flavor = "multi_thread")]
async fn several_matches_give_back_the_draft_from_the_tags() {
    several_matches_give_back(None).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn several_matches_give_back_a_typed_draft() {
    several_matches_give_back(Some("Typed Title")).await;
}

/// A check that changes nothing leaves the revision, stores what the pictures
/// say and clears the mark.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_that_changes_nothing_stores_what_the_pictures_say() {
    let fixture = Fixture::new("check-changes-nothing").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[], &["printed on the sleeve"]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let first = stored_draft(&fixture, &dir).await;
    let hash = fixture.content_hash(&dir);
    assert!(owed(&fixture, &hash).await);

    gate.open();
    finish(&fixture).await;

    assert_eq!(stored_draft(&fixture, &dir).await, first);
    assert!(!owed(&fixture, &hash).await);
    assert!(pictures_read(&fixture, &dir).await);
    let signals = fixture.stored_for(&dir).await.unwrap().signals.expect("signals are stored");
    assert!(format!("{signals:?}").contains("printed on the sleeve"), "{signals:?}");
}

/// A year that only a picture states reaches the draft of the same match.
#[tokio::test(flavor = "multi_thread")]
async fn a_year_that_a_picture_states_reaches_the_draft() {
    let fixture = Fixture::new("check-year").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[], &["1963", "2005 remaster"]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(stored_draft(&fixture, &dir).await.0.draft.pressing.year, "");

    gate.open();
    finish(&fixture).await;

    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));
    assert_eq!(stored_draft(&fixture, &dir).await.0.draft.pressing.year, "2005");
}

/// A run that a changed clue starts replaces the check and keeps what the
/// folder had before the first answer, which its own first answer with several
/// matches gives back, and the check's after it.
#[tokio::test(flavor = "multi_thread")]
async fn a_changed_clue_keeps_the_draft_from_before_the_first_answer() {
    let fixture = Fixture::new("check-clue-off").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.disc_id_candidate("Held Album");
    fixture.temp.write(dir.join("cover.jpg"), crate::test_fixtures::image_named("Held Album"));
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route("/discid/", 200, discid_json("mb-disc", "rg-disc", &[probed, 0]));
    fixture.provider.route(
        "/release/mb-disc?",
        200,
        mb_release_json("mb-disc", "rg-disc", &[probed, 0]),
    );
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE"), ("mb-other", "GB")]);
    fixture.scan(1).await;
    let before = stored_draft(&fixture, &dir).await.0;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-disc"));

    // With the Disc ID off, the title search finds several releases.
    let several = [("mb-title", "rg-title", "", "DE"), ("mb-second", "rg-title", "", "GB")];
    fixture.provider.reroute("/release?", 200, mb_barcode_search_json_placed(&several));
    change_lookups(&fixture, &dir, LookupChoiceEdit::SetDiscIdExcluded { excluded: true }).await;
    fixture.await_state(&dir, |row| row.release_link.is_none()).await;
    assert_eq!(stored_draft(&fixture, &dir).await.0, before);
    assert!(owed(&fixture, &fixture.content_hash(&dir)).await);
    gate.open();
    finish(&fixture).await;

    assert_eq!(picked(&fixture, &dir).await, None);
    assert_eq!(stored_draft(&fixture, &dir).await.0, before);
}

/// An edit ends the check, and the Retry after it gives a first answer that
/// owes one again.
#[tokio::test(flavor = "multi_thread")]
async fn a_retry_after_an_edit_checks_the_pictures() {
    let fixture = Fixture::new("check-after-edit").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let hash = fixture.content_hash(&dir);

    edit_title(&fixture, &dir, "Edited Title").await;
    assert!(!owed(&fixture, &hash).await);
    fixture.identification().rerun_identify(crate::CandidateKey::folder(&dir)).await.unwrap();
    fixture
        .await_state(&dir, |row| row.metadata_author == crate::MetadataAuthor::Identification)
        .await;
    assert!(owed(&fixture, &hash).await);
    gate.open();
    finish(&fixture).await;

    assert!(pictures_read(&fixture, &dir).await);
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-barcode"));
}

/// A run that replaced a check and is cancelled leaves the check owed.
#[tokio::test(flavor = "multi_thread")]
async fn cancelling_the_run_that_replaced_a_check_leaves_the_check() {
    let fixture = Fixture::new("check-after-cancel").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[], &["printed on the sleeve"]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let key = crate::CandidateKey::folder(&dir);

    fixture.provider.hold("/release?");
    let words = LookupChoiceEdit::SearchBy { album: "Other".to_string(), artist: String::new() };
    change_lookups(&fixture, &dir, words).await;
    fixture.provider.wait_for_request("/release?", 2).await;
    fixture.identification().cancel(vec![key]).await.unwrap();
    fixture.provider.release();
    gate.open();
    finish(&fixture).await;

    assert!(pictures_read(&fixture, &dir).await);
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
}

/// A check that starts between a cancel's write and the loop's word of it goes
/// on: the cancel stops the run that it ended, and not the check under the same
/// key.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_leaves_a_check_that_started_since_its_write() {
    let fixture = Fixture::new("check-before-cancel").await;
    let (gate, entered) = hold_pictures(&fixture.import, &[], &["printed on the sleeve"]);
    let entered = Arc::new(std::sync::Mutex::new(entered));
    let picture_reached = || {
        let entered = entered.clone();
        bae_util::test_spawn::on_blocking_pool(move || {
            entered.lock().unwrap().recv_timeout(HANG_GUARD).expect("a check reads the picture");
        })
    };
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    let key = crate::CandidateKey::folder(&dir);

    let context = fixture.context();
    let mut bus = fixture.import.every_event();
    let (commands, mut asked) = mpsc::unbounded_channel();
    let token = CancellationToken::new();
    let loop_token = token.clone();
    let queue = bae_util::test_spawn::task(async move {
        crate::identification::queue::run(&context, &loop_token, &mut bus, &mut asked).await;
    });
    fixture.await_identified_row(&dir).await;
    picture_reached().await;

    fixture.provider.hold("/release?");
    let words = LookupChoiceEdit::SearchBy { album: "Other".to_string(), artist: String::new() };
    fixture.import.edit_candidate_lookup_choices(&key, words).await.unwrap();
    commands.send(Command::Asked).unwrap();
    fixture.provider.wait_for_request("/release?", 2).await;

    let cancelled = fixture.import.cancel_identifications(vec![key.clone()]).await.unwrap();
    assert_eq!(cancelled.len(), 1);
    commands.send(Command::RestartChecks).unwrap();
    picture_reached().await;
    let (done, stopped) = oneshot::channel();
    commands.send(Command::Cancelled { asked: vec![key], cancelled, done }).unwrap();
    stopped.await.expect("the loop ends what was cancelled");
    fixture.provider.release();
    gate.open();
    let (drained, ended) = oneshot::channel();
    let drain = crate::identification::Drain::Every;
    commands.send(Command::AwaitDrained { drain, drained }).unwrap();
    tokio::time::timeout(HANG_GUARD, ended).await.expect("the queue drains").unwrap();

    assert!(pictures_read(&fixture, &dir).await);
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
    token.cancel();
    queue.await.unwrap();
}

/// A catalog number that the person picked off a picture stays picked through a
/// later run, also once the library was closed and opened and no reading of
/// the session holds it.
#[tokio::test(flavor = "multi_thread")]
async fn a_picked_catalog_number_outlives_the_session() {
    let fixture = Fixture::new("check-catalog-number").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[], &["ABCD-123"]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    gate.open();
    first_answer(&fixture, &dir).await;
    finish(&fixture).await;
    let key = crate::CandidateKey::folder(&dir);
    let chosen = |row: &crate::tables::DbImportCandidateState| {
        row.lookup_choices.chosen_catalogs == ["ABCD-123"]
    };

    let number = "ABCD-123".to_string();
    change_lookups(&fixture, &dir, LookupChoiceEdit::ChooseCatalog { number }).await;
    fixture.await_state(&dir, chosen).await;
    finish(&fixture).await;
    let searched = fixture.provider.count_containing("ABCD");
    assert!(searched > 0, "the run looks the number up");

    fixture.identification().stop();
    fixture.import.stop_and_join();
    let reopened = fixture.parts.start().await.unwrap();
    let (gate, held) = hold_pictures(&reopened, &[], &[]);
    gate.open();
    let identification = reopened.start_identification_queue();
    identification.rerun_identify(key).await.unwrap();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the queue drains");

    assert!(held.try_recv().is_err(), "a later run reads no picture again");
    assert!(chosen(&fixture.stored_for(&dir).await.unwrap()));
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
    identification.stop();
    reopened.stop_and_join();
}

/// Each of the person's decisions about a candidate.
#[derive(Debug, Clone, Copy)]
enum Decision {
    Pick,
    Album,
    KeepOwn,
    Unlink,
    FileTags,
    Clear,
    Field,
    Track,
    Cover,
    CueSheet,
    Skip,
    Combine,
    /// [`Decision::Combine`] of the two releases one folder holds, which is a
    /// reading of that folder.
    CombineFolder,
    Remove,
    Import,
}

/// Make `decision` about `dir`, whose first answer is stored.
async fn decide(fixture: &Fixture, dir: &Path, other: &Path, decision: Decision) {
    let import = &fixture.import;
    let key = crate::CandidateKey::folder(dir);
    match decision {
        Decision::Pick => {
            let link = fixture.stored_for(dir).await.unwrap().release_link.unwrap();
            let link = link.pressing().expect("the answer picked a pressing").clone();
            import
                .select_candidate_release(key, link, crate::CatalogApplySteps::unread())
                .await
                .unwrap();
        }
        Decision::Album => {
            import.set_candidate_album(&key, crate::AlbumPick::New).await.unwrap();
        }
        Decision::KeepOwn => {
            import.keep_candidate_draft(key).await.unwrap();
        }
        Decision::Unlink => {
            import.unlink_candidate_release(key).await.unwrap();
        }
        Decision::FileTags => {
            import.select_candidate_file_tags(key).await.unwrap();
        }
        Decision::Clear => {
            import.clear_candidate_metadata(key).await.unwrap();
        }
        Decision::Field => edit_title(fixture, dir, "Edited Title").await,
        Decision::Track => {
            let track = stored_draft(fixture, dir).await.0.draft.tracks[0].edit.clone();
            let title = crate::TrackChange::Title("Renamed".to_string());
            import.change_candidate_track(&key, track.id, Some(track.file), title).await.unwrap();
        }
        Decision::Cover => {
            let cover = crate::CoverSelection::Local("cover.jpg".to_string());
            import.set_candidate_cover(&key, cover).await.unwrap();
        }
        Decision::CueSheet => {
            let place = crate::folder_scanner::SheetPlace::Ignored;
            import.set_sheet_place(key, "Disc.cue".to_string(), place).await.unwrap();
        }
        Decision::Skip => import.set_candidate_skipped(key, true).await.unwrap(),
        Decision::Combine | Decision::CombineFolder => {
            let keys = vec![key, crate::CandidateKey::folder(other)];
            let combined = import.combine_candidates(keys).await.unwrap();
            import.separate_candidate(&combined).await.unwrap();
        }
        Decision::Remove => {
            import.remove_watched_folder(fixture.root.clone()).await.unwrap();
        }
        Decision::Import => {
            // The pick's cover may still be on its way, which the import
            // then waits for.
            let mut events = import.every_event();
            import.start_import(&key).await.unwrap();
            assert_eq!(await_import_ending(&mut events, &key).await.1, None);
        }
    }
}

/// A decision ends the check of its candidate, and what it wrote survives the
/// check, also once the library was closed and opened.
async fn a_decision_ends_the_check(decision: Decision) {
    let fixture = Fixture::importing("check-decisions").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let parent = match decision {
        Decision::CombineFolder => "Both/",
        _ => "",
    };
    let dir = fixture.pictured_candidate(&format!("{parent}Held Album"));
    let other = fixture.pictured_candidate(&format!("{parent}Held Other"));
    readable_cover(&fixture, &dir);
    if let Decision::CueSheet = decision {
        fixture.temp.write(
            dir.join("Disc.cue"),
            "FILE \"02 Test Track 2.flac\" WAVE\n  TRACK 01 AUDIO\n    INDEX 01 00:00:00\n",
        );
    }
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(2).await;
    let hash = fixture.content_hash(&dir);
    first_answer(&fixture, &dir).await;
    first_answer(&fixture, &other).await;
    assert!(owed(&fixture, &hash).await, "{decision:?}");

    decide(&fixture, &dir, &other, decision).await;
    assert!(!owed(&fixture, &hash).await, "{decision:?}");
    let decided = fixture.stored().await.remove(&hash);
    gate.open();
    finish(&fixture).await;

    let stored = fixture.stored().await.remove(&hash);
    assert_eq!(
        stored.as_ref().map(|row| &row.release_link),
        decided.as_ref().map(|row| &row.release_link),
        "{decision:?}"
    );
    assert_ne!(
        stored
            .and_then(|row| row.release_link)
            .and_then(|link| { link.pressing().map(|pressing| pressing.record.key().to_string()) }),
        Some("mb-barcode".to_string()),
        "{decision:?}"
    );

    fixture.identification().stop();
    fixture.import.stop_and_join();
    let reopened = fixture.parts.start().await.unwrap();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the queue drains");
    identification.stop();
    assert!(!owed(&fixture, &hash).await, "{decision:?} left a check for the next launch");
    reopened.stop_and_join();
}

macro_rules! decisions_end_the_check {
    ($($test:ident: $decision:ident,)*) => {$(
        #[tokio::test(flavor = "multi_thread")]
        async fn $test() {
            a_decision_ends_the_check(Decision::$decision).await;
        }
    )*};
}

decisions_end_the_check! {
    pick_ends_the_check: Pick,
    album_ends_the_check: Album,
    keep_own_ends_the_check: KeepOwn,
    unlink_ends_the_check: Unlink,
    file_tags_ends_the_check: FileTags,
    clear_ends_the_check: Clear,
    field_ends_the_check: Field,
    track_ends_the_check: Track,
    cover_ends_the_check: Cover,
    cue_sheet_ends_the_check: CueSheet,
    skip_ends_the_check: Skip,
    combine_ends_the_check: Combine,
    combine_folder_ends_the_check: CombineFolder,
    remove_ends_the_check: Remove,
    import_ends_the_check: Import,
}

/// Automatic import waits for the pictures of its own folder and of no other.
#[tokio::test(flavor = "multi_thread")]
async fn automatic_import_waits_for_its_own_pictures_alone() {
    let fixture = Fixture::importing("check-import").await;
    fixture.set_import_when_identified(true).await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[], &[]);
    let held = fixture.pictured_candidate("Held Album");
    let free = fixture.pictured_candidate("Free Second Album");
    readable_cover(&fixture, &held);
    readable_cover(&fixture, &free);
    route_catalogs(&fixture, &held, &[]);
    let (held_key, free_key) =
        (crate::CandidateKey::folder(&held), crate::CandidateKey::folder(&free));
    fixture.scan(2).await;
    let mut events = fixture.import.every_event();
    fixture.identification();

    assert_eq!(await_import_ending(&mut events, &free_key).await.1, None);
    fixture.await_identified_row(&held).await;
    assert!(owed(&fixture, &fixture.content_hash(&held)).await);
    gate.open();
    assert_eq!(await_import_ending(&mut events, &held_key).await.1, None);
}

/// A library closed between the two answers checks the pictures once it is
/// opened again and the app registers its reader, and imports nothing before.
#[tokio::test(flavor = "multi_thread")]
async fn a_reopened_library_checks_the_pictures_once_the_reader_is_there() {
    let fixture = Fixture::importing("check-reopen").await;
    fixture.set_import_when_identified(true).await;
    let (first_gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    readable_cover(&fixture, &dir);
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let hash = fixture.content_hash(&dir);
    assert!(owed(&fixture, &hash).await);
    fixture.identification().stop();
    first_gate.open();
    fixture.import.stop_and_join();
    assert!(owed(&fixture, &hash).await);

    let reopened = fixture.parts.start().await.unwrap();
    let mut events = reopened.every_event();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("nothing but the check is left, which waits for the reader");
    assert!(owed(&fixture, &hash).await);

    let (gate, _entered) = hold_pictures(&reopened, &[CODE], &[]);
    gate.open();
    let key = crate::CandidateKey::folder(&dir);
    assert_eq!(await_import_ending(&mut events, &key).await.1, None);
    assert!(!owed(&fixture, &hash).await);
    assert_eq!(imported_records(&fixture).await, ["musicbrainz mb-barcode"]);
    identification.stop();
    reopened.stop_and_join();
}

/// Each catalog record of what the library imported.
async fn imported_records(fixture: &Fixture) -> Vec<String> {
    crate::test_fixtures::library_rows::every_release_record(&fixture.db).await
}

/// With the drive gone, a check keeps its mark and nothing is imported; once a
/// scan finds the folder again, the check runs.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_of_a_folder_out_of_reach_waits_for_a_scan() {
    let fixture = Fixture::importing("check-drive-gone").await;
    fixture.set_import_when_identified(true).await;
    let (first_gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    readable_cover(&fixture, &dir);
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let hash = fixture.content_hash(&dir);
    fixture.identification().stop();
    first_gate.open();
    fixture.import.stop_and_join();
    let first = fixture.stored().await.remove(&hash).expect("stored").release_link;
    let away = fixture.temp.join("away");
    fixture.temp.rename(&fixture.root, &away);

    let reopened = fixture.parts.start().await.unwrap();
    let (gate, _entered) = hold_pictures(&reopened, &[CODE], &[]);
    gate.open();
    let mut events = reopened.every_event();
    let identification = reopened.start_identification_queue();
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the check waits for a scan to find the folder");

    assert!(owed(&fixture, &hash).await);
    assert_eq!(fixture.stored().await.remove(&hash).expect("stored").release_link, first);
    assert!(
        !drain_events(&mut events)
            .iter()
            .any(|event| matches!(event, ImportEvent::ImportProgress { .. })),
        "nothing is imported before the pictures are read"
    );

    fixture.temp.rename(&away, &fixture.root);
    fixture.read_root(&reopened, &fixture.root).await;
    let key = crate::CandidateKey::folder(&dir);
    assert_eq!(await_import_ending(&mut events, &key).await.1, None);
    assert!(!owed(&fixture, &hash).await);
    assert_eq!(imported_records(&fixture).await, ["musicbrainz mb-barcode"]);
    identification.stop();
    reopened.stop_and_join();
}

/// A folder renamed while its check is owed keeps the check, and so does one
/// moved out of the watched folder and back.
#[tokio::test(flavor = "multi_thread")]
async fn a_renamed_or_moved_folder_keeps_its_check() {
    let fixture = Fixture::new("check-renamed").await;
    let (gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let renamed = fixture.root.join("Held Album Renamed");
    let away = fixture.temp.join("away");

    fixture.temp.rename(&dir, &renamed);
    fixture.read_root(&fixture.import, &fixture.root).await;
    fixture.temp.rename(&renamed, &away);
    fixture.read_root(&fixture.import, &fixture.root).await;
    fixture.temp.rename(&away, &renamed);
    fixture.read_root(&fixture.import, &fixture.root).await;
    gate.open();
    finish(&fixture).await;

    assert_eq!(picked(&fixture, &renamed).await.as_deref(), Some("mb-barcode"));
    assert!(!owed(&fixture, &fixture.content_hash(&renamed)).await);
}

/// A cancel that reaches a folder whose lookup is over leaves its check going.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_leaves_a_running_check() {
    let fixture = Fixture::new("check-outlives-cancel").await;
    let (gate, entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    bae_util::test_spawn::on_blocking_pool(move || entered.recv_timeout(HANG_GUARD))
        .await
        .expect("the check reads the picture");

    let key = crate::CandidateKey::folder(&dir);
    fixture.identification().cancel(vec![key]).await.unwrap();
    gate.open();
    finish(&fixture).await;

    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-barcode"));
}

/// A picture whose file can't be read is left out and counts as read: the
/// barcode of the other corrects the match, the answer is final, and the folder
/// is imported.
#[tokio::test(flavor = "multi_thread")]
async fn a_picture_that_cannot_be_read_is_left_out_of_the_check() {
    let fixture = Fixture::importing("check-picture-unread").await;
    fixture.set_import_when_identified(true).await;
    let (first_gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    readable_cover(&fixture, &dir);
    // Named to be read before the cover.
    let back = dir.join("back.jpg");
    write_picture(&fixture, &back, b"Back");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let hash = fixture.content_hash(&dir);
    fixture.identification().stop();
    first_gate.open();
    fixture.import.stop_and_join();
    assert!(owed(&fixture, &hash).await);
    let away = fixture.temp.join("away.jpg");
    fixture.temp.rename(&back, &away);

    let reopened = fixture.parts.start().await.unwrap();
    let mut events = reopened.every_event();
    let (gate, _entered) = hold_pictures(&reopened, &[CODE], &[]);
    let identification = reopened.start_identification_queue();
    // Once the check is past the missing picture, and held at the cover, the
    // file comes back, as the import reads it.
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = events.recv().await.expect("the events stay open");
            if let ImportEvent::SignalsUpdated { artwork, .. } = event {
                if matches!(artwork, ArtworkScan::Reading { position: 2, .. }) {
                    return;
                }
            }
        }
    })
    .await
    .expect("the check goes on to the cover");
    fixture.temp.rename(&away, &back);
    gate.open();

    let key = crate::CandidateKey::folder(&dir);
    assert_eq!(await_import_ending(&mut events, &key).await.1, None);
    assert!(!owed(&fixture, &hash).await);
    assert!(pictures_read(&fixture, &dir).await);
    assert_eq!(imported_records(&fixture).await, ["musicbrainz mb-barcode"]);
    identification.stop();
    reopened.stop_and_join();
}

/// A library closed while it owes the check of its one folder, whose pictures
/// print [`CODE`], and whose first answer picked another release.
async fn closed_owing_a_check(name: &str) -> (Fixture, PathBuf) {
    let fixture = Fixture::importing(name).await;
    let (first_gate, _entered) = hold_pictures(&fixture.import, &[CODE], &[]);
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    fixture.identification().stop();
    first_gate.open();
    fixture.import.stop_and_join();
    assert!(owed(&fixture, &fixture.content_hash(&dir)).await);
    (fixture, dir)
}

/// A library that can't read its owed checks as it opens reads them again, and
/// runs them once the store works.
#[tokio::test(flavor = "multi_thread")]
async fn a_library_reads_its_owed_checks_again_once_the_store_works() {
    let (fixture, dir) = closed_owing_a_check("check-store-fails").await;
    let hash = fixture.content_hash(&dir);
    let reopened = fixture.parts.start().await.unwrap();
    let (gate, _entered) = hold_pictures(&reopened, &[CODE], &[]);
    gate.open();
    crate::tables::ImportTables::lose_picture_checks_for_test(fixture.temp.path()).await;

    let identification = reopened.start_identification_queue();
    fixture.bugs.reported_about("import_candidate_picture_check").await;
    crate::tables::ImportTables::find_picture_checks_for_test(fixture.temp.path()).await;

    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the check runs");
    assert!(!owed(&fixture, &hash).await);
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-barcode"));
    identification.stop();
    reopened.stop_and_join();
}

/// A check that could not reach its folder, while the store refuses to say so,
/// waits for a scan once the store takes that, and then runs.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_out_of_reach_waits_for_a_scan_once_the_store_says_so() {
    let (fixture, dir) = closed_owing_a_check("check-unreached-refused").await;
    let hash = fixture.content_hash(&dir);
    let away = fixture.temp.join("away");
    fixture.temp.rename(&fixture.root, &away);
    let reopened = fixture.parts.start().await.unwrap();
    let (gate, _entered) = hold_pictures(&reopened, &[CODE], &[]);
    gate.open();
    crate::tables::ImportTables::refuse_check_stops_for_test(fixture.temp.path()).await;

    let identification = reopened.start_identification_queue();
    fixture.bugs.reported_about("planted: no stop is stored").await;
    crate::tables::ImportTables::take_check_stops_for_test(fixture.temp.path()).await;
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the check waits for a scan to find the folder");
    assert!(owed(&fixture, &hash).await);
    assert_eq!(fixture.bugs.reports().len(), 1, "{:?}", fixture.bugs.reports());

    fixture.temp.rename(&away, &fixture.root);
    fixture.read_root(&reopened, &fixture.root).await;
    tokio::time::timeout(HANG_GUARD, identification.drained_for_test())
        .await
        .expect("the check runs");
    assert!(!owed(&fixture, &hash).await);
    identification.stop();
    reopened.stop_and_join();
}
