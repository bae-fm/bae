//! What a built version must not hold: MusicBrainz's release notes and what it
//! says of a release's covers, neither of which is public domain.

use crate::{files, BuildError};
use bae_catalog_service::format::File;
use std::io::Read;
use std::path::Path;

/// The members no document may have, as JSON writes them. A quote inside a
/// string is escaped, so these bytes are a member's name wherever they are.
const FORBIDDEN: [&str; 2] = ["\"annotation\":", "\"cover-art-archive\":"];

/// Fail when a document of the version in `directory` has a member it must not.
pub(crate) fn built(directory: &Path) -> Result<(), BuildError> {
    for file in File::ALL.into_iter().filter(|file| file.holds_documents()) {
        let mut pieces = Vec::new();
        for piece in 0.. {
            let path = directory.join(format!("{}.{piece}", file.name()));
            if files::length(&path)?.is_none() {
                break;
            }
            pieces.push(path);
        }
        // A file of no documents, such as the recordings of a dump with no
        // ISRC, has no piece.
        if pieces.is_empty() {
            continue;
        }
        let mut bytes: Box<dyn Read> = Box::new(std::io::empty());
        for path in pieces {
            bytes = Box::new(bytes.chain(files::open(&path)?));
        }
        let decoder = zstd::stream::read::Decoder::new(bytes).map_err(BuildError::Dump)?;
        forbidden_in(decoder)?;
    }
    Ok(())
}

fn forbidden_in(mut documents: impl Read) -> Result<(), BuildError> {
    let finders = FORBIDDEN.map(memchr::memmem::Finder::new);
    // The bytes before a chunk that a member's name can start in.
    let kept = FORBIDDEN.iter().map(|member| member.len()).max().unwrap_or(0);
    let mut window: Vec<u8> = Vec::new();
    let mut chunk = vec![0; 1 << 20];
    loop {
        let length = documents.read(&mut chunk).map_err(BuildError::Dump)?;
        if length == 0 {
            return Ok(());
        }
        window.extend_from_slice(&chunk[..length]);
        for (finder, member) in finders.iter().zip(FORBIDDEN) {
            if finder.find(&window).is_some() {
                return Err(BuildError::Forbidden(member));
            }
        }
        window.drain(..window.len().saturating_sub(kept));
    }
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
