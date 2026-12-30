//! Audio the tests of this crate and the crates above it import: short FLAC
//! tracks and a 96 kHz one (tests/fixtures/flac), a CUE/APE album beside two
//! FLAC tracks of its own (tests/fixtures/cue_ape), and ALAC and AAC files
//! with a sheet for one of them (test-fixtures/alac); and those files copied
//! with the tags a test wants written on them.

pub mod audio_layout_files;
pub mod drafts;
pub mod gate;
pub mod mapping_files;
mod sheets;
pub mod tagged;

pub use sheets::cue_text;

use std::path::{Path, PathBuf};

use bae_util::test_files::{read_fixture, TestFolder};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFile};
use lofty::tag::TagExt;

/// The schema the tests of import's own values open a store on: the library
/// under import's tables, with the local cache, records, people and
/// membership, and preferences.
#[cfg(test)]
pub static BASE_TEST_SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[
        bae_store::SCHEMA_PARTS,
        bae_local_cache::SCHEMA_PARTS,
        bae_records::SCHEMA_PARTS,
        bae_members::SCHEMA_PARTS,
        bae_preferences::SCHEMA_PARTS,
    ]);
    &SCHEMA
};

/// The JPEG magic bytes, which are all the import checks to take a file as an
/// image.
const JPEG_MAGIC: [u8; 5] = [0xFF, 0xD8, 0xFF, 0xE0, 0x00];

/// The bytes of an image file that holds `name` after the JPEG magic, so an
/// analyzer that is handed only an image's bytes can tell which image it is.
pub fn image_named(name: &str) -> Vec<u8> {
    let mut image = JPEG_MAGIC.to_vec();
    image.extend_from_slice(name.as_bytes());
    image
}

/// The name [`image_named`] put in `image`; empty for an image with none.
pub fn image_name(image: &[u8]) -> &str {
    std::str::from_utf8(&image[JPEG_MAGIC.len()..]).expect("an image named by image_named")
}

/// The checked-in fixture folders: `flac`, `cue_ape` and `logs`.
pub fn fixtures_dir() -> PathBuf {
    bae_util::test_files::repo_root().join("core/bae-import/base/tests/fixtures")
}

/// The FLAC tracks' folder: `01 Test Track 1.flac` to `03 Test Track 3.flac`
/// and `96khz_test.flac`.
pub fn flac_dir() -> PathBuf {
    bae_util::test_files::repo_root().join("core/bae-import/base/tests/fixtures/flac")
}

/// The ALAC and AAC files' folder: `silence-alac.m4a`, `silence-aac.m4a`,
/// and `cue-alac.m4a` with the `cue-alac.cue` that splits it.
pub fn alac_dir() -> PathBuf {
    bae_util::test_files::repo_root().join("core/bae-import/base/test-fixtures/alac")
}

/// The CUE/APE album's folder: `Test Album.ape`, `Test Album.cue`, and two
/// tracks as FLAC files of their own.
pub fn cue_ape_dir() -> PathBuf {
    bae_util::test_files::repo_root().join("core/bae-import/base/tests/fixtures/cue_ape")
}

/// The text of `path`, a file committed to the repo.
pub fn read_fixture_text(path: impl AsRef<Path>) -> String {
    let path = path.as_ref();
    String::from_utf8(read_fixture(path))
        .unwrap_or_else(|error| panic!("test fixture {} is not UTF-8: {error}", path.display()))
}

/// Copy the files of bae-audio's CUE/FLAC album, a FLAC image of a disc with
/// its sheet and two tracks as FLAC files of their own, to `folder`.
#[cfg(test)]
pub(crate) fn copy_cue_flac_album(folder: &TestFolder) {
    for name in [
        "02 Test Artist - Track Two (White Noise).flac",
        "03 Test Artist - Track Three (Brown Noise).flac",
        "Test Album.cue",
        "Test Album.flac",
    ] {
        folder.copy_fixture(bae_audio::test_fixtures::cue_flac_dir().join(name), name);
    }
}

/// The tags of the audio file at `path` in `folder`.
pub fn read_tagged(folder: &TestFolder, path: impl AsRef<Path>) -> TaggedFile {
    lofty::read_from(&mut folder.open(path)).expect("read for tagging")
}

/// Write `tagged`'s tags to the audio file at `path` in `folder`.
pub fn save_tagged(folder: &TestFolder, path: impl AsRef<Path>, tagged: &TaggedFile) {
    let mut file = folder.open_with(path, std::fs::OpenOptions::new().read(true).write(true));
    tagged.save_to(&mut file, WriteOptions::default()).expect("write tags");
}

/// Write one tag of a kind of its own, such as `VorbisComments` or `Ilst`, to
/// the audio file at `path` in `folder`.
pub fn save_tag(folder: &TestFolder, path: impl AsRef<Path>, tag: &impl TagExt) {
    let mut file = folder.open_with(path, std::fs::OpenOptions::new().read(true).write(true));
    tag.save_to(&mut file, WriteOptions::default()).expect("write tag");
}

/// The bytes of a FLAC (a copy of the test fixture) carrying `title` as its
/// title, so an Unknown-identity import can map it from file metadata.
pub fn tagged_flac_bytes(title: &str) -> Vec<u8> {
    use lofty::prelude::*;
    use lofty::probe::Probe;
    use lofty::tag::{Tag, TagType};

    let mut flac = std::io::Cursor::new(read_fixture(flac_dir().join("01 Test Track 1.flac")));
    let mut tagged = Probe::new(&mut flac)
        .guess_file_type()
        .expect("guess the type")
        .read()
        .expect("read for tagging");
    let mut tag = Tag::new(TagType::VorbisComments);
    tag.set_title(title.to_string());
    tag.set_artist("Artist Name".to_string());
    tag.set_album("Album Title".to_string());
    tag.insert_text(ItemKey::AlbumArtist, "Artist Name".to_string());
    tag.set_track(1);
    tagged.insert_tag(tag);
    tagged.save_to(&mut flac, WriteOptions::default()).expect("write tags");
    flac.into_inner()
}

/// Copy the fixture `source` to `dest` in `folder`, stamp Vorbis-comment tags
/// on it (title, artist, album, album artist, year, track), and return the
/// destination's full path. For tests that need a tagged audio file derived
/// from a specific fixture.
pub fn copy_and_tag(
    source: &Path,
    folder: &TestFolder,
    dest: impl AsRef<Path>,
    title: &str,
    artist: &str,
    album_title: &str,
    album_artist: &str,
    year: u16,
    track: u32,
) -> PathBuf {
    use lofty::prelude::*;
    use lofty::tag::items::Timestamp;
    use lofty::tag::{Tag, TagType};

    let dest = folder.copy_fixture(source, dest);
    let mut tagged = read_tagged(folder, &dest);
    let mut tag = Tag::new(TagType::VorbisComments);
    tag.set_title(title.to_string());
    tag.set_artist(artist.to_string());
    tag.set_album(album_title.to_string());
    tag.insert_text(ItemKey::AlbumArtist, album_artist.to_string());
    tag.set_date(Timestamp {
        year,
        month: None,
        day: None,
        hour: None,
        minute: None,
        second: None,
    });
    tag.set_track(track);
    tagged.insert_tag(tag);
    save_tagged(folder, &dest, &tagged);
    dest
}

// ── States a run publishes, as the tests of what stores them build them ───────

#[cfg(any(test, feature = "test-utils"))]
pub fn signals_context(track_count: u32) -> bae_identify::state::SignalsContext {
    bae_identify::state::SignalsContext {
        origin: bae_catalogs::AudioOrigin::default(),
        providers: Vec::new(),
        servers: Default::default(),
        choices: Default::default(),
        lookups: Default::default(),
        artwork: bae_identify::signals::ArtworkScan::Absent,
        disc: bae_identify::state::DiscIdEvidence {
            signal: bae_identify::signals::DiscIdSignal::Absent,
            ..Default::default()
        },
        barcode: Default::default(),
        catalog: Default::default(),
        search: Default::default(),
        text: Default::default(),
        text_settled: true,
        audio: bae_identify::signals::AudioFacts { track_count, ..Default::default() },
        documents: bae_identify::documents::DocumentReading::Pending,
        pressings: Vec::new(),
        full_reads: Vec::new(),
        isrc: Default::default(),
        track_titles: Vec::new(),
    }
}

#[cfg(any(test, feature = "test-utils"))]
pub fn run(number: u64) -> crate::IdentifyRunId {
    crate::IdentifyRunId::for_test(number)
}

#[cfg(any(test, feature = "test-utils"))]
/// A run's state partway through, which the runtime records as running.
pub fn triangulating() -> bae_identify::IdentifyState {
    bae_identify::IdentifyState::Triangulating {
        discid: bae_identify::DiscidProgress::Computing,
        barcode: bae_identify::BarcodeProgress::Scanning,
        catalog: bae_identify::CatalogProgress::Skipped,
        isrc: bae_identify::IsrcProgress::Skipped,
        search: bae_identify::SearchProgress::Pending,
        context: signals_context(9),
    }
}

#[cfg(any(test, feature = "test-utils"))]
pub fn manual_only() -> bae_identify::IdentifyState {
    bae_identify::IdentifyState::ManualOnly {
        ledger: None,
        track_count: 9,
        context: signals_context(9),
    }
}

#[cfg(any(test, feature = "test-utils"))]
/// `state` as its run's rows read it back, with no signals stored beside it.
pub fn published(state: bae_identify::IdentifyState) -> bae_identify::PublishedRun {
    bae_identify::PublishedRun {
        outcome: bae_identify::RunOutcome::of(&state).expect("a test publishes a run's state"),
        cards: Default::default(),
    }
}

#[cfg(any(test, feature = "test-utils"))]
pub fn extracted_signals() -> bae_identify::signals::SettledSignals {
    bae_identify::signals::SettledSignals::of(bae_identify::signals::Signals {
        pane: bae_identify::signals::PaneSignals {
            origin: bae_catalogs::AudioOrigin::default(),
            disc_id: bae_identify::signals::DiscIdSignal::Absent,
            barcode: bae_identify::signals::BarcodeSignal::Settled { codes: Vec::new() },
            text: bae_identify::signals::TextSignal::Settled {
                catalogs: Vec::new(),
                free_text: Vec::new(),
            },
            isrcs: Vec::new(),
            track_titles: Vec::new(),
        },
        text_pool: Vec::new(),
    })
    .expect("no signal is still scanning")
}

/// Sessions over a library opened on `schema`, for a test that
/// reads the tables above the sessions.
#[cfg(any(test, feature = "test-utils"))]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub async fn test_sessions_over(
    schema: &'static bae_store::Schema,
) -> (crate::catalog_sessions::CatalogSessions, bae_store::Store, TestFolder) {
    let temp_dir = TestFolder::new();
    let db = bae_store::Store::new_test(
        schema,
        temp_dir.path(),
        std::sync::Arc::new(coven::SystemClock),
    )
    .await;
    let sessions = crate::catalog_sessions::CatalogSessions::new(
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        db.clone(),
        bae_preferences::PreferencesRow::new(db.clone()),
        bae_diagnostics::Diagnostics::noop(),
        tokio::runtime::Handle::current(),
    );
    (sessions, db, temp_dir)
}
