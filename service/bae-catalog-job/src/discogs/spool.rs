//! Releases set aside in parts, so that the build holds one part's releases at
//! a time. An album's releases are in one part.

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

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    put_number(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

fn put_strings(out: &mut Vec<u8>, strings: &[String]) {
    put_number(out, strings.len() as u64);
    for string in strings {
        put_bytes(out, string.as_bytes());
    }
}

fn strings(cursor: &mut Cursor<'_>) -> Result<Vec<String>, BuildError> {
    let count = cursor.small().map_err(damaged)?;
    (0..count)
        .map(|_| {
            let bytes = cursor.length_and_bytes().map_err(damaged)?;
            std::str::from_utf8(bytes)
                .map(str::to_string)
                .map_err(|error| BuildError::Malformed(error.to_string()))
        })
        .collect()
}

fn damaged(error: Damaged) -> BuildError {
    BuildError::Malformed(error.to_string())
}

pub(super) struct Writer {
    parts: Vec<zstd::stream::write::Encoder<'static, BufWriter<std::fs::File>>>,
    record: Vec<u8>,
}

impl Writer {
    pub(super) fn create(directory: &Path) -> Result<Self, BuildError> {
        files::create_directory(directory)?;
        let parts = (0..PARTS)
            .map(|part| {
                let file = files::create(&path(directory, part))?;
                zstd::stream::write::Encoder::new(BufWriter::new(file), 1)
                    .map_err(BuildError::Compress)
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { parts, record: Vec::new() })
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
        let mut length = Vec::new();
        put_number(&mut length, record.len() as u64);
        let out = &mut self.parts[part(release) as usize];
        out.write_all(&length).and_then(|()| out.write_all(record)).map_err(BuildError::Write)
    }

    pub(super) fn finish(self) -> Result<(), BuildError> {
        for part in self.parts {
            part.finish().and_then(|mut file| file.flush()).map_err(BuildError::Write)?;
        }
        Ok(())
    }
}

/// The releases of `part`, ordered by album and then id, and the file they
/// were in removed.
pub(super) fn take(directory: &Path, part: u32) -> Result<Vec<(Release, Words)>, BuildError> {
    let path = path(directory, part);
    let bytes = zstd::stream::decode_all(files::open(&path)?).map_err(BuildError::Dump)?;
    files::remove(&path)?;
    let mut cursor = Cursor(&bytes);
    let mut releases = Vec::new();
    while !cursor.is_empty() {
        let mut record = Cursor(cursor.length_and_bytes().map_err(damaged)?);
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
    }
    releases.sort_unstable_by_key(|(release, _)| (release.master, release.id));
    Ok(releases)
}
