//! How many times this test binary has read each file, by what read it, so a
//! test can assert that asking about a folder again reads nothing off disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// What read a file. A probe's runs are counted where the probe runs, by
/// `bae_audio::test_reads`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileRead {
    /// Its header was checked for the image its name says.
    ImageCheck,
    /// It was parsed as a CUE sheet.
    CueParse,
    /// It was opened as a song: for FFmpeg's probe, its tags, or both.
    SongOpen,
    /// It was read as a rip log.
    RipLog,
    /// It was read as an AccurateRip report.
    AccurateRipReport,
    /// It was read as a text file.
    TextFile,
    /// It was opened to make a copy of the picture it holds, or to read
    /// the picture whole.
    PictureOriginal,
}

fn counts() -> &'static Mutex<HashMap<(FileRead, PathBuf), u64>> {
    static COUNTS: OnceLock<Mutex<HashMap<(FileRead, PathBuf), u64>>> = OnceLock::new();
    COUNTS.get_or_init(Default::default)
}

/// Count one `read` of `path`.
pub fn record(read: FileRead, path: &Path) {
    *counts()
        .lock()
        .expect("file read counts mutex poisoned")
        .entry((read, path.to_path_buf()))
        .or_default() += 1;
}

/// How many times `read` has read `path`.
pub fn count(read: FileRead, path: &Path) -> u64 {
    counts()
        .lock()
        .expect("file read counts mutex poisoned")
        .get(&(read, path.to_path_buf()))
        .copied()
        .unwrap_or(0)
}

/// Count one read of the document at `path` as `input`.
pub(crate) fn record_input(input: crate::left_out::InputRead, path: &Path) {
    use crate::left_out::InputRead;
    let read = match input {
        InputRead::RipLog => FileRead::RipLog,
        InputRead::AccurateRipReport => FileRead::AccurateRipReport,
        InputRead::TextFile => FileRead::TextFile,
        _ => unreachable!("a scan reads no other input as a document: {input:?}"),
    };
    record(read, path);
}
