//! Reads MusicBrainz's dump, a bzip2 tar of one tab-separated file for each
//! table, and keeps the columns of the tables the build reads.
//!
//! The annotation tables aren't among them: what editors write about a release
//! isn't public domain. Nor are the tables of the covers, which the dump keeps
//! in an archive of its own that the job doesn't download.

use crate::{decompress, files, BuildError};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::path::Path;

/// Each table read and the columns kept of it, in the order they are kept.
pub(super) const TABLES: &[(&str, &[usize])] = &[
    ("release", &[0, 1, 2, 3, 4, 5, 6, 9, 10]),
    ("release_country", &[0, 1, 2, 3, 4]),
    ("release_unknown_country", &[0, 1, 2, 3]),
    ("release_label", &[1, 2, 3]),
    ("label", &[0, 1, 2]),
    ("medium", &[0, 1, 2, 3]),
    ("medium_format", &[0, 1]),
    ("medium_cdtoc", &[1, 2]),
    ("cdtoc", &[0, 1]),
    ("track", &[2, 3, 4, 5, 6, 7, 8, 11]),
    ("recording", &[0, 1, 2, 3]),
    ("artist_credit_name", &[0, 1, 2, 3, 4]),
    ("artist", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 16]),
    ("artist_alias", &[1, 2, 6]),
    ("artist_alias_type", &[0, 1]),
    ("artist_type", &[0, 1]),
    ("release_group", &[0, 1, 2, 3, 4]),
    ("release_group_primary_type", &[0, 3]),
    ("release_group_secondary_type", &[0, 1, 3]),
    ("release_group_secondary_type_join", &[0, 1]),
    ("url", &[0, 2]),
    ("isrc", &[1, 2]),
    ("l_artist_recording", &[1, 2, 3, 6, 7]),
    ("l_artist_release", &[1, 2, 3, 6, 7]),
    ("l_artist_work", &[1, 2, 3, 6, 7]),
    ("l_recording_work", &[1, 2, 3, 6]),
    ("l_work_work", &[1, 2, 3, 6]),
    ("l_artist_artist", &[1, 2, 3, 6]),
    ("l_artist_url", &[1, 2, 3]),
    ("l_artist_release_group", &[1, 2, 3, 6]),
    ("l_release_url", &[1, 2, 3]),
    ("l_release_group_url", &[1, 2, 3]),
    ("link", &[0, 1, 2, 3, 4, 5, 6, 7, 10]),
    ("link_type", &[0, 6]),
    ("link_attribute", &[0, 1]),
    ("link_attribute_type", &[0, 4, 5]),
    ("link_attribute_credit", &[0, 1, 2]),
    ("link_attribute_text_value", &[0, 1, 2]),
    ("work", &[0, 1, 2, 3, 4]),
    ("work_type", &[0, 1]),
    ("iso_3166_1", &[0, 1]),
    ("release_status", &[0, 1]),
    ("release_packaging", &[0, 1]),
    ("release_gid_redirect", &[0, 1]),
    ("release_group_gid_redirect", &[0, 1]),
    ("artist_gid_redirect", &[0, 1]),
    ("work_gid_redirect", &[0, 1]),
    ("recording_gid_redirect", &[0, 1]),
    ("area", &[0, 2, 3]),
    ("l_area_area", &[1, 2, 3]),
];

/// The file the kept columns of `table` are in.
pub(super) fn table_file(directory: &Path, table: &str) -> std::path::PathBuf {
    directory.join(format!("{table}.tsv.zst"))
}

/// Write the kept columns of each table of `dump` into `directory`.
pub(super) fn extract(dump: &Path, directory: &Path) -> Result<(), BuildError> {
    files::create_directory(directory)?;
    let compressed = BufReader::new(files::open(dump)?);
    let decoder = bzip2::read::MultiBzDecoder::new(compressed);
    decompress::ahead(decoder, |tar| unpack(tar, directory))
}

fn unpack(tar: impl Read, directory: &Path) -> Result<(), BuildError> {
    let mut archive = tar::Archive::new(tar);
    let mut written = HashSet::new();
    for entry in archive.entries().map_err(BuildError::Dump)? {
        let entry = entry.map_err(BuildError::Dump)?;
        let path = entry.path().map_err(BuildError::Dump)?.into_owned();
        let table = TABLES.iter().find(|(table, _)| path == Path::new("mbdump").join(table));
        let Some(&(table, columns)) = table else { continue };
        let file = files::create(&table_file(directory, table))?;
        let mut out = zstd::stream::write::Encoder::new(BufWriter::new(file), 1)
            .map_err(BuildError::Compress)?;
        select(BufReader::with_capacity(1 << 20, entry), table, columns, &mut out)?;
        out.finish().and_then(|mut file| file.flush()).map_err(BuildError::Write)?;
        written.insert(table);
        tracing::info!(table, "extracted");
    }
    match TABLES.iter().find(|(table, _)| !written.contains(table)) {
        Some((table, _)) => Err(BuildError::Malformed(format!("the dump has no table {table}"))),
        None => Ok(()),
    }
}

/// Copy `columns` of each row of `rows`.
fn select(
    mut rows: impl BufRead,
    table: &str,
    columns: &[usize],
    out: &mut impl Write,
) -> Result<(), BuildError> {
    let mut line = Vec::new();
    let mut cells: Vec<(usize, usize)> = Vec::new();
    loop {
        line.clear();
        if rows.read_until(b'\n', &mut line).map_err(BuildError::Dump)? == 0 {
            return Ok(());
        }
        let row = line.strip_suffix(b"\n").unwrap_or(&line);
        cells.clear();
        let mut start = 0;
        for tab in memchr::memchr_iter(b'\t', row).chain([row.len()]) {
            cells.push((start, tab));
            start = tab + 1;
        }
        for (position, &column) in columns.iter().enumerate() {
            let &(from, to) = cells.get(column).ok_or_else(|| {
                BuildError::Malformed(format!("a row of {table} has no column {column}"))
            })?;
            if position > 0 {
                out.write_all(b"\t").map_err(BuildError::Write)?;
            }
            out.write_all(&row[from..to]).map_err(BuildError::Write)?;
        }
        out.write_all(b"\n").map_err(BuildError::Write)?;
    }
}
