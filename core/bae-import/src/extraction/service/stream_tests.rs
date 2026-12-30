//! The streamed pass over the artwork: a snapshot per image read, in the
//! images' order whatever order the reads finish in, no more than
//! `IMAGES_IN_FLIGHT` reads at once across every pass, and a pass that a
//! failed read or a cancel stops.

use crate::extraction::service::tests::*;
use crate::extraction::service::*;
use crate::extraction::{ArtworkAnalysis, ArtworkAnalyzer, ArtworkUnreadable};
use bae_identify::signals::{ArtworkScan, TextOrigin};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex as StdMutex;

#[tokio::test(flavor = "multi_thread")]
async fn emits_fast_pass_then_ocr_then_settled() {
    // The folder name carries a catalog bracket, the parent an artist name.
    let tmp = TestFolder::new();
    let parent = tmp.path().join("Artist Name");
    tmp.create_folder(&parent);
    let folder = parent.join("1989 - Album Title [XX34b]");
    tmp.create_folder(&folder);
    tmp.write(folder.join("01 - Track.flac"), fixture_flac());
    tmp.write(folder.join("Cover.jpg"), crate::test_fixtures::image_named("Cover.jpg"));
    tmp.write(folder.join("Back.jpg"), crate::test_fixtures::image_named("Back.jpg"));

    let analyzer: Arc<dyn ArtworkAnalyzer> = Arc::new(
        StubAnalyzer::new()
            .with("Cover.jpg", vec!["WPCR-80001".to_string()])
            .with("Back.jpg", vec!["Extra Line".to_string()]),
    );
    let (_handle, mut rx, _run, _lib_tmp) = start_signals(folder.clone(), analyzer).await;

    // The fast pass, one per image but the last, then the settled snapshot.
    let snapshots = collect_snapshots(&mut rx, 3).await;
    assert_eq!(snapshots.len(), 3);
    let artwork: Vec<&ArtworkScan> = snapshots.iter().map(|(_, a)| a).collect();
    assert_eq!(
        artwork,
        vec![
            &ArtworkScan::Reading { current: Some("Back.jpg".to_string()), position: 1, total: 2 },
            &ArtworkScan::Reading { current: Some("Cover.jpg".to_string()), position: 2, total: 2 },
            &ArtworkScan::Done { total: 2 },
        ]
    );
    let signals: Vec<Signals> = snapshots.into_iter().map(|(s, _)| s).collect();

    // While scanning, the bracket is a catalog and the path components are free text.
    assert!(
        matches!(signals[0].text, TextSignal::Scanning { .. }),
        "fast-pass text should be Scanning, got {:?}",
        signals[0].text,
    );
    assert!(
        signals[0].text.catalogs().iter().any(|c| c == "XX34b"),
        "expected folder-bracket catalog in fast pass, got {:?}",
        signals[0].text.catalogs(),
    );
    assert!(
        signals[0]
            .text
            .free_text()
            .iter()
            .any(|s| s.contains("Artist Name") || s.contains("Album Title")),
        "expected folder/parent path components in fast pass, got {:?}",
        signals[0].text.free_text(),
    );

    // Artwork is OCR'd in sorted order — Back.jpg, then Cover.jpg.
    assert!(signals[1].text.catalogs().iter().any(|c| c == "XX34b"));

    assert!(
        matches!(signals[2].text, TextSignal::Settled { .. }),
        "final text should be Settled, got {:?}",
        signals[2].text,
    );
    assert!(signals[2].text.catalogs().iter().any(|c| c == "XX34b"));
    assert!(signals[2].text.catalogs().iter().any(|c| c == "WPCR-80001"));
}

/// The digits printed under a back cover's bars are the code, read off that
/// image and spelled as the CUE sheet's; the image's other lines still reach
/// the text pool.
#[tokio::test(flavor = "multi_thread")]
async fn a_barcode_printed_as_text_on_the_artwork_is_a_barcode_sighting() {
    let tmp = TestFolder::new();
    let folder = tmp.path().join("Some Folder");
    tmp.create_folder(&folder);
    tmp.write(folder.join("audio.flac"), fixture_flac());
    tmp.write(folder.join("Back.jpg"), crate::test_fixtures::image_named("Back.jpg"));
    let cue = "CATALOG 0012345678905\n\
FILE \"audio.flac\" WAVE\n  \
  TRACK 01 AUDIO\n    \
    INDEX 01 00:00:00\n";
    tmp.write(folder.join("Album.cue"), cue);

    let analyzer: Arc<dyn ArtworkAnalyzer> = Arc::new(StubAnalyzer::new().with(
        "Back.jpg",
        vec![
            "Artist Alpha".to_string(),
            "0 12345 67890 5".to_string(),
            "5 012345 678901".to_string(),
        ],
    ));
    let (_handle, mut rx, _run, _lib_tmp) = start_signals(folder, analyzer).await;

    // The fast pass, then the settled snapshot after the one image.
    let signals = collect_signals(&mut rx, 2).await;
    let settled = &signals[1];
    assert!(matches!(settled.barcode, BarcodeSignal::Settled { .. }));
    assert_eq!(
        settled.barcode.codes(),
        [
            SourcedValue::in_file("0012345678905".to_string(), "Album.cue".to_string()),
            SourcedValue::in_file("0012345678905".to_string(), "Back.jpg".to_string()),
        ]
    );
    assert!(
        settled.text_pool.iter().any(|line| line.text == "Artist Alpha"),
        "the image's text still reaches the pool, got {:?}",
        settled.text_pool,
    );
}

/// Where the detector decodes the bars and the recognizer reads the digits
/// under them, the image holds one sighting of the code.
#[tokio::test(flavor = "multi_thread")]
async fn the_bars_and_their_printed_digits_are_one_sighting() {
    struct BarsAndDigits;
    impl ArtworkAnalyzer for BarsAndDigits {
        fn analyze(&self, _image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable> {
            Ok(ArtworkAnalysis {
                barcodes: vec!["5012345678900".to_string()],
                text_lines: vec!["5 012345 678900".to_string()],
            })
        }
    }

    let tmp = TestFolder::new();
    let folder = tmp.path().join("Some Folder");
    tmp.create_folder(&folder);
    tmp.write(folder.join("audio.flac"), fixture_flac());
    tmp.write(folder.join("Back.jpg"), crate::test_fixtures::image_named("Back.jpg"));

    let (_handle, mut rx, _run, _lib_tmp) = start_signals(folder, Arc::new(BarsAndDigits)).await;

    let signals = collect_signals(&mut rx, 2).await;
    assert_eq!(
        signals[1].barcode.codes(),
        [SourcedValue::in_file("5012345678900".to_string(), "Back.jpg".to_string())]
    );
}

/// The pool takes an image's lines without the spaces at their ends, and none
/// too short to say anything.
#[tokio::test(flavor = "multi_thread")]
async fn an_images_lines_reach_the_pool_trimmed_and_of_readable_length() {
    struct SpacedLines;
    impl ArtworkAnalyzer for SpacedLines {
        fn analyze(&self, _image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable> {
            Ok(ArtworkAnalysis {
                barcodes: Vec::new(),
                text_lines: vec!["  ab ".to_string(), "  Artist Alpha ".to_string()],
            })
        }
    }

    let tmp = TestFolder::new();
    let folder = tmp.path().join("Some Folder");
    tmp.create_folder(&folder);
    tmp.write(folder.join("audio.flac"), fixture_flac());
    tmp.write(folder.join("Back.jpg"), crate::test_fixtures::image_named("Back.jpg"));

    let (_handle, mut rx, _run, _lib_tmp) = start_signals(folder, Arc::new(SpacedLines)).await;

    let signals = collect_signals(&mut rx, 2).await;
    let lines: Vec<_> = signals[1].text_pool.iter().map(|line| line.text.as_str()).collect();
    assert!(lines.contains(&"Artist Alpha"), "{lines:?}");
    assert!(!lines.iter().any(|line| line.trim() == "ab"), "{lines:?}");
}

/// Every surface a folder carries puts its lines in the pool, each with the
/// surface it came from and with its punctuation and separators kept.
#[tokio::test(flavor = "multi_thread")]
async fn every_surface_lands_in_the_text_pool() {
    let tmp = TestFolder::new();
    let folder = build_release(
        &tmp,
        "Artist Alpha - Album Title [16033-2]",
        &["Artist Alpha - Back Cover.jpg"],
        &[("info.txt", "Label One Records, Inc.\n")],
    );
    let cue = r#"PERFORMER "Artist Alpha"
FILE "01 - Track.flac" WAVE
  TRACK 01 AUDIO
    INDEX 01 00:00:00
"#;
    tmp.write(folder.join("Album.cue"), cue);

    let analyzer: Arc<dyn ArtworkAnalyzer> = Arc::new(
        StubAnalyzer::new()
            .with("Artist Alpha - Back Cover.jpg", vec!["Made in US · 1976".to_string()]),
    );
    let (_handle, mut rx, _run, _lib_tmp) = start_signals(folder, analyzer).await;

    let signals = collect_signals(&mut rx, 2).await;
    let pool = &signals[signals.len() - 1].text_pool;
    let found = |text: &str| pool.iter().find(|line| line.text == text);

    let folder_line = found("Artist Alpha - Album Title [16033-2]")
        .unwrap_or_else(|| panic!("the folder's own name, as written; got {pool:?}"));
    assert_eq!(folder_line.origin, TextOrigin::FolderName);

    let filename_line = found("Artist Alpha - Back Cover")
        .unwrap_or_else(|| panic!("the image's file name; got {pool:?}"));
    assert_eq!(filename_line.origin, TextOrigin::Filename);

    let cue_line =
        found("Artist Alpha").unwrap_or_else(|| panic!("the CUE PERFORMER; got {pool:?}"));
    assert_eq!(cue_line.origin, TextOrigin::CueSheet);

    let text_file_line =
        found("Label One Records, Inc.").unwrap_or_else(|| panic!("the .txt line; got {pool:?}"));
    assert_eq!(text_file_line.origin, TextOrigin::TextFile);

    let ocr_line =
        found("Made in US · 1976").unwrap_or_else(|| panic!("the OCR line; got {pool:?}"));
    assert_eq!(ocr_line.origin, TextOrigin::Artwork);
}

/// One line read twice off one surface is pooled once.
#[tokio::test(flavor = "multi_thread")]
async fn a_line_read_twice_off_one_surface_is_pooled_once() {
    let tmp = TestFolder::new();
    let folder = build_release(&tmp, "Some Folder", &["front.jpg"], &[]);
    let analyzer: Arc<dyn ArtworkAnalyzer> =
        Arc::new(StubAnalyzer::new().with(
            "front.jpg",
            vec!["Label One Records".to_string(), "Label One Records".to_string()],
        ));
    let (_handle, mut rx, _run, _lib_tmp) = start_signals(folder, analyzer).await;

    let signals = collect_signals(&mut rx, 2).await;
    let pool = &signals[signals.len() - 1].text_pool;
    assert_eq!(
        pool.iter().filter(|line| line.text == "Label One Records").count(),
        1,
        "got {pool:?}",
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_image_read_that_panics_leaves_the_image_out() {
    let tmp = TestFolder::new();
    let folder = build_release(&tmp, "Some Folder", &["cover.jpg"], &[]);
    let (handle, _tx, mut rx, _lib_tmp) = make_service().await;
    handle.register_analyzer(Arc::new(PanicAnalyzer));
    let source = folder_source(&handle, folder).await;
    let ExtractionSource::Candidate { candidate } = &source else {
        unreachable!("a folder source is a candidate");
    };
    let key = candidate.files.content_hash();
    let mut run = handle.start(
        IdentifyRunId::for_test(1),
        crate::CandidateKey::test("cand-1"),
        source,
        crate::extraction::Pictures::read_for_test(),
    );

    let snapshots = collect_snapshots(&mut rx, 2).await;
    run_ended(&mut run).await;
    let (signals, artwork) = &snapshots[1];
    assert_eq!(*artwork, ArtworkScan::Done { total: 1 });
    assert!(matches!(signals.text, TextSignal::Settled { .. }), "got {:?}", signals.text);
    assert_eq!(signals.barcode, BarcodeSignal::Settled { codes: Vec::new() });
    assert!(
        handle.inner.settled.get_cloned(&key).is_none(),
        "the reading that left an image out was kept"
    );
}

/// An image the platform can't read is left out, and the reading is not kept
/// as settled, so the next run reads the image again.
#[tokio::test(flavor = "multi_thread")]
async fn an_unreadable_image_is_left_out_and_the_reading_is_not_kept_as_settled() {
    struct Unreadable;
    impl ArtworkAnalyzer for Unreadable {
        fn analyze(&self, _image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable> {
            Err(ArtworkUnreadable { detail: "truncated JPEG".to_string() })
        }
    }

    let tmp = TestFolder::new();
    let folder = build_release(&tmp, "Some Folder", &["cover.jpg"], &[]);
    let (handle, _tx, mut rx, _lib_tmp) = make_service().await;
    handle.register_analyzer(Arc::new(Unreadable));
    let source = folder_source(&handle, folder).await;
    let ExtractionSource::Candidate { candidate } = &source else {
        unreachable!("a folder source is a candidate");
    };
    let key = candidate.files.content_hash();
    let mut run = handle.start(
        IdentifyRunId::for_test(1),
        crate::CandidateKey::test("cand-1"),
        source,
        crate::extraction::Pictures::read_for_test(),
    );

    let snapshots = collect_snapshots(&mut rx, 2).await;
    run_ended(&mut run).await;
    assert_eq!(snapshots[1].1, ArtworkScan::Done { total: 1 });
    assert!(
        handle.inner.settled.get_cloned(&key).is_none(),
        "the reading that left an image out was kept"
    );
}

/// A run cancelled mid-OCR never reaches its `Settled` snapshot.
#[tokio::test(flavor = "multi_thread")]
async fn cancelled_ocr_run_does_not_settle() {
    let tmp = TestFolder::new();
    let folder = build_release(&tmp, "Some Folder", &["p1.jpg", "p2.jpg", "p3.jpg"], &[]);
    let (gate, held, entries) = bae_import_base::test_fixtures::gate::closed();
    let analyzer: Arc<dyn ArtworkAnalyzer> = Arc::new(
        StubAnalyzer::new()
            .with("p1.jpg", vec!["Artist A".to_string()])
            .with("p2.jpg", vec!["Artist B".to_string()])
            .with("p3.jpg", vec!["Artist C".to_string()])
            .gated(held),
    );
    let (handle, _tx, mut rx, _lib_tmp) = make_service().await;
    handle.register_analyzer(analyzer);
    let mut watch = start(&handle, folder).await;

    ocr_entered(entries).await;
    handle.cancel(&crate::CandidateKey::test("cand-1"));
    gate.open();
    run_ended(&mut watch).await;

    let settled: Vec<Signals> = delivered_signals(&mut rx).into_iter().filter(settled).collect();
    assert!(
        settled.is_empty(),
        "cancelled OCR run must not emit a Settled snapshot, got {settled:?}"
    );
}

/// A pass waiting for a read permit, while other passes' reads hold every
/// one, reads nothing once it is cancelled, even when a permit frees at the
/// same moment. The runtime runs one task at a time, so the pass is parked
/// waiting when the test cancels it and frees the permits, and finds both at
/// once when it next runs; each attempt is that moment again.
#[tokio::test]
async fn a_cancelled_pass_waiting_for_a_read_starts_none() {
    let tmp = TestFolder::new();
    let folder = build_release(&tmp, "Some Folder", &["p1.jpg"], &[]);
    let analyzer = Arc::new(StubAnalyzer::new().with("p1.jpg", vec!["Line".to_string()]));
    let (handle, _tx, _rx, _lib_tmp) = make_service().await;
    handle.register_analyzer(analyzer.clone());
    for attempt in 0..32 {
        let reads_elsewhere = handle
            .inner
            .image_reads
            .clone()
            .acquire_many_owned(IMAGES_IN_FLIGHT as u32)
            .await
            .unwrap();
        let key = crate::CandidateKey::test(&format!("cand-{attempt}"));
        let mut watch = handle.start(
            IdentifyRunId::for_test(1),
            key.clone(),
            folder_source(&handle, folder.clone()).await,
            crate::extraction::Pictures::read_for_test(),
        );
        // The pass sends its first snapshot just before it waits for a permit,
        // and runs on until it waits before the test runs again.
        tokio::time::timeout(HANG_GUARD, watch.wait_for(|snapshot| snapshot.is_some()))
            .await
            .expect("the pass reaches its images")
            .expect("the pass is running");

        handle.cancel(&key);
        drop(reads_elsewhere);
        run_ended(&mut watch).await;

        assert_eq!(analyzer.calls(), 0, "attempt {attempt}: the cancelled pass started a read");
    }
}

/// Answers each image only once every image before it in `finish_order` has
/// been answered, so a test fixes the order the reads finish in. The image
/// named `panics_on` panics on its turn instead of answering.
struct OrderedAnalyzer {
    finish_order: Vec<String>,
    panics_on: Option<String>,
    answered: StdMutex<usize>,
    turn_changed: Condvar,
}

impl OrderedAnalyzer {
    fn new(finish_order: Vec<String>) -> Self {
        Self {
            finish_order,
            panics_on: None,
            answered: StdMutex::new(0),
            turn_changed: Condvar::new(),
        }
    }

    fn panicking_on(mut self, name: &str) -> Self {
        self.panics_on = Some(name.to_string());
        self
    }
}

impl ArtworkAnalyzer for OrderedAnalyzer {
    fn analyze(&self, image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable> {
        let name = crate::test_fixtures::image_name(image).to_string();
        let turn = self
            .finish_order
            .iter()
            .position(|finishes| *finishes == name)
            .expect("every image has a turn");
        let answered = self
            .turn_changed
            .wait_timeout_while(self.answered.lock().unwrap(), HANG_GUARD, |answered| {
                *answered < turn
            })
            .unwrap();
        assert!(!answered.1.timed_out(), "{name} waited for its turn");
        let mut answered = answered.0;
        *answered += 1;
        drop(answered);
        self.turn_changed.notify_all();
        if self.panics_on.as_deref() == Some(name.as_str()) {
            panic!("OCR analyzer panicked on {name}");
        }
        Ok(image_analysis(&name))
    }
}

/// What each image reads: a line naming it, and on `p3.jpg` a barcode, so
/// both the text pool and the barcode sightings depend on the order images
/// are taken in.
fn image_analysis(name: &str) -> ArtworkAnalysis {
    ArtworkAnalysis {
        barcodes: if name == "p3.jpg" { vec!["5012345678900".to_string()] } else { Vec::new() },
        text_lines: vec![format!("Line read off {name}"), "Catalog CAT-1001".to_string()],
    }
}

/// `count` image names, in the order the folder lists them.
fn image_names(count: usize) -> Vec<String> {
    (1..=count).map(|n| format!("p{n}.jpg")).collect()
}

fn folder_with(tmp: &TestFolder, images: &[String]) -> PathBuf {
    let names: Vec<&str> = images.iter().map(String::as_str).collect();
    build_release(tmp, "Album Title [XX34b]", &names, &[])
}

/// Every snapshot of one pass over `folder` with `analyzer`, through its end.
async fn pass_snapshots(
    folder: PathBuf,
    analyzer: Arc<dyn ArtworkAnalyzer>,
    expected: usize,
) -> Vec<(Signals, ArtworkScan)> {
    let (_handle, mut rx, mut run, _lib_tmp) = start_signals(folder, analyzer).await;
    let snapshots = collect_snapshots(&mut rx, expected).await;
    run_ended(&mut run).await;
    assert_no_more_snapshots(&mut rx, "the pass's last snapshot");
    snapshots
}

/// Reads that finish last image first send the snapshots, progress and
/// settled signals that reads finishing in the images' order send.
#[tokio::test(flavor = "multi_thread")]
async fn reads_finishing_out_of_order_send_what_reads_in_order_send() {
    let tmp = TestFolder::new();
    let images = image_names(IMAGES_IN_FLIGHT);
    let folder = folder_with(&tmp, &images);
    // The fast pass, one per image but the last, then the settled snapshot.
    let expected = images.len() + 1;

    let in_order =
        pass_snapshots(folder.clone(), Arc::new(OrderedAnalyzer::new(images.clone())), expected)
            .await;
    let reversed: Vec<String> = images.iter().rev().cloned().collect();
    let last_first =
        pass_snapshots(folder, Arc::new(OrderedAnalyzer::new(reversed)), expected).await;

    assert_eq!(last_first, in_order);
    let progress: Vec<&ArtworkScan> = in_order.iter().map(|(_, artwork)| artwork).collect();
    let mut reading: Vec<ArtworkScan> = images
        .iter()
        .enumerate()
        .map(|(index, name)| ArtworkScan::Reading {
            current: Some(name.clone()),
            position: index as u32 + 1,
            total: images.len() as u32,
        })
        .collect();
    reading.push(ArtworkScan::Done { total: images.len() as u32 });
    assert_eq!(progress, reading.iter().collect::<Vec<_>>());
    let settled = &in_order[images.len()].0;
    let artwork_lines: Vec<&str> = settled
        .text_pool
        .iter()
        .filter(|line| line.text.starts_with("Line read off"))
        .map(|line| line.text.as_str())
        .collect();
    let in_image_order: Vec<String> =
        images.iter().map(|name| format!("Line read off {name}")).collect();
    assert_eq!(artwork_lines, in_image_order);
    assert_eq!(
        settled.barcode,
        BarcodeSignal::Settled {
            codes: vec![SourcedValue::in_file("5012345678900".to_string(), "p3.jpg".to_string())]
        }
    );
}

/// Counts the reads under way at once, each held until the test opens the
/// gate.
struct ConcurrencyAnalyzer {
    reading: AtomicUsize,
    most_at_once: AtomicUsize,
    calls: AtomicUsize,
    gate: bae_import_base::test_fixtures::gate::Held,
}

impl ArtworkAnalyzer for ConcurrencyAnalyzer {
    fn analyze(&self, _image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let reading = self.reading.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_at_once.fetch_max(reading, Ordering::SeqCst);
        self.gate.pass();
        self.reading.fetch_sub(1, Ordering::SeqCst);
        Ok(ArtworkAnalysis::empty())
    }
}

/// Wait until `IMAGES_IN_FLIGHT` reads have entered the held analyzer, and
/// check that no other read can start while they are held: a read starts
/// only with a permit of `image_reads`, and every one is held.
async fn bound_reached_and_held(
    entries: std::sync::mpsc::Receiver<()>,
    image_reads: &tokio::sync::Semaphore,
) -> std::sync::mpsc::Receiver<()> {
    let entries = bae_util::test_spawn::on_blocking_pool(move || {
        for _ in 0..IMAGES_IN_FLIGHT {
            entries.recv_timeout(HANG_GUARD).expect("the bound's worth of images are read at once");
        }
        entries
    })
    .await;
    assert_eq!(
        image_reads.available_permits(),
        0,
        "no image starts while the bound's worth are being read"
    );
    entries
}

fn concurrency_analyzer(
    gate: bae_import_base::test_fixtures::gate::Held,
) -> Arc<ConcurrencyAnalyzer> {
    Arc::new(ConcurrencyAnalyzer {
        reading: AtomicUsize::new(0),
        most_at_once: AtomicUsize::new(0),
        calls: AtomicUsize::new(0),
        gate,
    })
}

/// `IMAGES_IN_FLIGHT` images are read at once, and no more: while they are
/// all held no other image starts.
#[tokio::test(flavor = "multi_thread")]
async fn no_more_than_the_bound_are_read_at_once() {
    let tmp = TestFolder::new();
    let images = image_names(IMAGES_IN_FLIGHT * 3);
    let folder = folder_with(&tmp, &images);
    let (gate, held, entries) = bae_import_base::test_fixtures::gate::closed();
    let analyzer = concurrency_analyzer(held);
    let (handle, mut rx, mut run, _lib_tmp) = start_signals(folder, analyzer.clone()).await;

    let entries = bound_reached_and_held(entries, &handle.inner.image_reads).await;
    gate.open();
    let snapshots = collect_snapshots(&mut rx, images.len() + 1).await;
    run_ended(&mut run).await;
    drop(entries);

    assert_eq!(
        snapshots.last().map(|(_, artwork)| artwork),
        Some(&ArtworkScan::Done { total: images.len() as u32 })
    );
    assert_eq!(analyzer.calls.load(Ordering::SeqCst), images.len());
    assert_eq!(analyzer.most_at_once.load(Ordering::SeqCst), IMAGES_IN_FLIGHT);
}

/// Two passes running at once share the bound: between them no more than
/// `IMAGES_IN_FLIGHT` images are read at once, and both settle.
#[tokio::test(flavor = "multi_thread")]
async fn passes_running_at_once_share_the_bound() {
    let tmp = TestFolder::new();
    let images = image_names(IMAGES_IN_FLIGHT * 2);
    let names: Vec<&str> = images.iter().map(String::as_str).collect();
    let first = build_release(&tmp, "Album Title A", &names, &[]);
    let second = build_release(&tmp, "Album Title B", &names, &[]);
    let (gate, held, entries) = bae_import_base::test_fixtures::gate::closed();
    let analyzer = concurrency_analyzer(held);
    let (handle, _tx, mut rx, _lib_tmp) = make_service().await;
    handle.register_analyzer(analyzer.clone());
    let mut first_run = handle.start(
        IdentifyRunId::for_test(1),
        crate::CandidateKey::test("cand-1"),
        folder_source(&handle, first).await,
        crate::extraction::Pictures::read_for_test(),
    );
    let mut second_run = handle.start(
        IdentifyRunId::for_test(2),
        crate::CandidateKey::test("cand-2"),
        folder_source(&handle, second).await,
        crate::extraction::Pictures::read_for_test(),
    );

    let entries = bound_reached_and_held(entries, &handle.inner.image_reads).await;
    gate.open();
    let snapshots = collect_snapshots(&mut rx, 2 * (images.len() + 1)).await;
    run_ended(&mut first_run).await;
    run_ended(&mut second_run).await;
    drop(entries);

    let done = ArtworkScan::Done { total: images.len() as u32 };
    assert_eq!(
        snapshots.iter().filter(|(_, artwork)| *artwork == done).count(),
        2,
        "both passes settle"
    );
    assert_eq!(analyzer.calls.load(Ordering::SeqCst), 2 * images.len());
    assert_eq!(analyzer.most_at_once.load(Ordering::SeqCst), IMAGES_IN_FLIGHT);
}

/// An image whose read dies is left out: the images before and after it add
/// what was read off them.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_read_leaves_its_image_out_of_the_pass() {
    let tmp = TestFolder::new();
    let images = image_names(IMAGES_IN_FLIGHT);
    let folder = folder_with(&tmp, &images);
    // p1 finishes, then the images after p2, then p2 panics.
    let finish_order = vec![
        "p1.jpg".to_string(),
        "p4.jpg".to_string(),
        "p3.jpg".to_string(),
        "p2.jpg".to_string(),
    ];
    let analyzer = Arc::new(OrderedAnalyzer::new(finish_order).panicking_on("p2.jpg"));

    // The fast pass, a snapshot after each image but the last, then the
    // settled one.
    let snapshots = pass_snapshots(folder, analyzer, images.len() + 1).await;

    let (settled, artwork) = &snapshots[images.len()];
    assert_eq!(*artwork, ArtworkScan::Done { total: images.len() as u32 });
    let read: Vec<&str> = settled
        .text_pool
        .iter()
        .filter_map(|line| line.text.strip_prefix("Line read off "))
        .collect();
    assert_eq!(read, vec!["p1.jpg", "p3.jpg", "p4.jpg"]);
    assert!(
        matches!(&settled.barcode, BarcodeSignal::Settled { codes } if codes.len() == 1),
        "p3's barcode is a sighting, got {:?}",
        settled.barcode
    );
}
