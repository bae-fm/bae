//! Records set aside in parts, so that the build holds one part's records at a
//! time. The releases of an album are in one part, and so are an artist's
//! parts in releases.

use super::answers::Release;
use super::words::Words;
use crate::{files, BuildError};
use bae_catalog_service::format::{put_number, Cursor, Damaged};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

pub(super) const PARTS: u32 = 128;

/// The part of the release's album.
fn part(release: &Release) -> u32 {
    match release.master {
        0 => release.id % PARTS,
        master => master % PARTS,
    }
}

fn path(directory: &Path, part: u32) -> PathBuf {
    directory.join(format!("{part}.zst"))
}

pub(super) fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    put_number(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

pub(super) fn put_strings(out: &mut Vec<u8>, strings: &[String]) {
    put_number(out, strings.len() as u64);
    for string in strings {
        put_bytes(out, string.as_bytes());
    }
}

pub(super) fn string(cursor: &mut Cursor<'_>) -> Result<String, BuildError> {
    let bytes = cursor.length_and_bytes().map_err(damaged)?;
    std::str::from_utf8(bytes)
        .map(str::to_string)
        .map_err(|error| BuildError::Malformed(error.to_string()))
}

pub(super) fn strings(cursor: &mut Cursor<'_>) -> Result<Vec<String>, BuildError> {
    let count = cursor.small().map_err(damaged)?;
    (0..count).map(|_| string(cursor)).collect()
}

pub(super) fn damaged(error: Damaged) -> BuildError {
    BuildError::Malformed(error.to_string())
}

type Part = zstd::stream::write::Encoder<'static, BufWriter<std::fs::File>>;

/// Records written into numbered parts of a directory.
pub(super) struct Records {
    directory: PathBuf,
    /// Each part that has a record.
    parts: Vec<Option<Part>>,
}

impl Records {
    pub(super) fn create(directory: &Path) -> Result<Self, BuildError> {
        files::create_directory(directory)?;
        Ok(Self { directory: directory.to_path_buf(), parts: Vec::new() })
    }

    pub(super) fn add(&mut self, part: u32, record: &[u8]) -> Result<(), BuildError> {
        let at = part as usize;
        if self.parts.len() <= at {
            self.parts.resize_with(at + 1, || None);
        }
        let out = match &mut self.parts[at] {
            Some(out) => out,
            empty @ None => {
                let file = files::create(&path(&self.directory, part))?;
                let out = zstd::stream::write::Encoder::new(BufWriter::new(file), 1)
                    .map_err(BuildError::Compress)?;
                empty.insert(out)
            }
        };
        let mut length = Vec::new();
        put_number(&mut length, record.len() as u64);
        out.write_all(&length).and_then(|()| out.write_all(record)).map_err(BuildError::Write)
    }

    /// Complete each part, and give the number after the last one.
    pub(super) fn finish(self) -> Result<u32, BuildError> {
        let count = self.parts.len() as u32;
        for part in self.parts.into_iter().flatten() {
            part.finish().and_then(|mut file| file.flush()).map_err(BuildError::Write)?;
        }
        Ok(count)
    }
}

/// Give each record of `part` to `each`, and remove the file it was in. A part
/// that no record was written to has none.
pub(super) fn read(
    directory: &Path,
    part: u32,
    mut each: impl FnMut(Cursor<'_>) -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    let path = path(directory, part);
    if files::length(&path)?.is_none() {
        return Ok(());
    }
    let bytes = zstd::stream::decode_all(files::open(&path)?).map_err(BuildError::Dump)?;
    files::remove(&path)?;
    let mut cursor = Cursor(&bytes);
    while !cursor.is_empty() {
        each(Cursor(cursor.length_and_bytes().map_err(damaged)?))?;
    }
    Ok(())
}

/// The releases set aside, each with what a search finds it by.
pub(super) struct Writer {
    records: Records,
    record: Vec<u8>,
}

impl Writer {
    pub(super) fn create(directory: &Path) -> Result<Self, BuildError> {
        Ok(Self { records: Records::create(directory)?, record: Vec::new() })
    }

    pub(super) fn add(&mut self, release: &Release, words: &Words) -> Result<(), BuildError> {
        let record = &mut self.record;
        record.clear();
        put_number(record, u64::from(release.master));
        put_number(record, u64::from(release.id));
        put_bytes(record, &release.answer);
        put_bytes(record, &release.entry);
        for list in [
            &words.title,
            &words.artist,
            &words.track_artist,
            &words.label,
            &words.barcodes,
            &words.catalog_numbers,
        ] {
            put_strings(record, list);
        }
        self.records.add(part(release), record)
    }

    pub(super) fn finish(self) -> Result<(), BuildError> {
        self.records.finish().map(drop)
    }
}

/// The releases of `part`, ordered by album and then id, and the file they
/// were in removed.
pub(super) fn take(directory: &Path, part: u32) -> Result<Vec<(Release, Words)>, BuildError> {
    let mut releases = Vec::new();
    read(directory, part, |mut record| {
        let release = Release {
            master: record.small().map_err(damaged)?,
            id: record.small().map_err(damaged)?,
            answer: record.length_and_bytes().map_err(damaged)?.to_vec(),
            entry: record.length_and_bytes().map_err(damaged)?.to_vec(),
        };
        let words = Words {
            title: strings(&mut record)?,
            artist: strings(&mut record)?,
            track_artist: strings(&mut record)?,
            label: strings(&mut record)?,
            barcodes: strings(&mut record)?,
            catalog_numbers: strings(&mut record)?,
        };
        releases.push((release, words));
        Ok(())
    })?;
    releases.sort_unstable_by_key(|(release, _)| (release.master, release.id));
    Ok(releases)
}
