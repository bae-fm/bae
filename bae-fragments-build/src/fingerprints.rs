//! The fingerprints a crate's build writes beside its compiled reads: the
//! piece of each of the crate's parts and test parts, and, in bae-store's
//! build, the base every library's fingerprint starts from. A library's
//! texts are the base and the pieces of the parts it creates, which coven
//! merges and checks the library's whole schema against as it opens.

use bae_schema_manifest::{test_part_piece_file, Migration, MigrationPart, BASE_PIECE_FILE};
use sqlive_compose::compiler::{pieces_after, Output, SchemaFingerprint, Setup, SetupPieces};

/// What one kind of device's compile of a crate used and gave.
pub(crate) struct Compiled {
    pub(crate) output: Output,
    pub(crate) migration: Migration,
    pub(crate) setup: Setup,
}

/// How much of a setup is coven's: the setup lists coven's texts, functions
/// and collations before the migration's.
struct CovenShare {
    sql: usize,
    functions: usize,
    collations: usize,
}

impl CovenShare {
    fn of_coven() -> Self {
        let setup = coven_schema::compiler_setup();
        Self {
            sql: setup.sql.len(),
            functions: setup.functions.len(),
            collations: setup.collations.len(),
        }
    }
}

fn merged<'a>(
    pieces: impl IntoIterator<Item = &'a SchemaFingerprint>,
    what: &str,
) -> Result<SchemaFingerprint, String> {
    let mut merged = SchemaFingerprint::default();
    for piece in pieces {
        merged.merge(piece).map_err(|error| format!("the pieces of {what} disagree: {error}"))?;
    }
    Ok(merged)
}

/// The base of every library's fingerprint: what SQLite shows before any
/// setup, and coven's own texts, functions and collations.
fn base(pieces: &SetupPieces, coven: &CovenShare) -> Result<SchemaFingerprint, String> {
    merged(
        std::iter::once(&pieces.before)
            .chain(&pieces.functions[..coven.functions])
            .chain(&pieces.collations[..coven.collations])
            .chain(&pieces.sql[..coven.sql]),
        "coven's setup",
    )
}

/// The piece of `part`: its SQL texts' pieces and the pieces of the functions
/// and collations it names.
fn part_piece(
    part: &MigrationPart,
    device: &Compiled,
    coven: &CovenShare,
) -> Result<SchemaFingerprint, String> {
    let pieces = &device.output.pieces;
    let mut parts: Vec<&SchemaFingerprint> =
        pieces.sql[coven.sql + part.sql.start..coven.sql + part.sql.end].iter().collect();
    for name in &part.functions {
        let position = device
            .migration
            .functions
            .iter()
            .position(|function| &function.name == name)
            .ok_or_else(|| format!("the migration declares no function {name}"))?;
        parts.push(&pieces.functions[coven.functions + position]);
    }
    for name in &part.collations {
        let position = device
            .migration
            .collations
            .iter()
            .position(|collation| collation == name)
            .ok_or_else(|| format!("the migration declares no collation {name}"))?;
        parts.push(&pieces.collations[coven.collations + position]);
    }
    merged(parts, &format!("{} part {}", part.crate_name, part.number))
}

/// The files, by name under `OUT_DIR/fingerprints`, that the build of
/// `crate_name` writes from `device`'s compile: the piece of each of the
/// crate's parts and test parts and of its view part, and the base when the
/// crate is bae-store.
pub(crate) fn files(crate_name: &str, device: &Compiled) -> Result<Vec<(String, String)>, String> {
    let coven = CovenShare::of_coven();
    let mut files = Vec::new();
    if crate_name == "bae-store" {
        let base = base(&device.output.pieces, &coven)?;
        files.push((BASE_PIECE_FILE.to_owned(), base.encode()));
    }
    let view_piece = device.output.view_part.piece.encode();
    files.push((bae_schema_manifest::VIEW_PART_PIECE_FILE.to_owned(), view_piece));
    for part in device.migration.parts.iter().filter(|part| part.crate_name == crate_name) {
        let piece = part_piece(part, device, &coven)?;
        files.push((bae_schema_manifest::part_piece_file(part.number), piece.encode()));
    }
    for test in device.migration.test_parts.iter().filter(|test| test.crate_name == crate_name) {
        let pieces = pieces_after(&device.setup, &test.sql)
            .map_err(|error| format!("test part {}: {error}", test.static_name))?;
        let piece = merged(&pieces, &format!("test part {}", test.static_name))?;
        files.push((test_part_piece_file(&test.static_name), piece.encode()));
    }
    Ok(files)
}
