//! Builds a version of Discogs from its dump of releases, masters and artists.
//!
//! Documents are numbered album by album: a master, then its releases. A
//! search's results in order of number are then in few blocks of a file.

mod answers;
mod people;
mod spool;
mod words;
mod xml;

use crate::write::{Documents, Keys, Version};
use crate::{decompress, files, BuildError};
use bae_catalog_service::format::{File, Kind};
use flate2::read::MultiGzDecoder;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::io::BufReader;
use std::path::Path;
use xml::Element;

/// The files of one dump.
pub(crate) struct Dump<'a> {
    pub(crate) releases: &'a Path,
    pub(crate) masters: &'a Path,
    pub(crate) artists: &'a Path,
}

/// Give `each` what `make` makes of the `tag` elements of the gzipped `dump`,
/// in batches, in the dump's order.
fn read<T: Send>(
    dump: &Path,
    tag: &str,
    make: impl Fn(&Element) -> Result<T, BuildError> + Sync,
    mut each: impl FnMut(Vec<T>) -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    let decoder = MultiGzDecoder::new(BufReader::new(files::open(dump)?));
    decompress::ahead(decoder, |xml| {
        xml::elements(xml, tag, |batch| {
            let made = batch
                .par_iter()
                .map(|element| make(&Element::parse(element)?))
                .collect::<Result<Vec<_>, _>>()?;
            each(made)
        })
    })
}

/// The documents and keys of a version as they are written.
struct Writing {
    documents: Documents,
    entries: Documents,
    keys: Keys,
    next: u32,
}

impl Writing {
    fn master(&mut self, id: u32, answer: Vec<u8>) -> Result<(), BuildError> {
        self.keys.number(Kind::Group, &id.to_be_bytes(), self.next);
        self.documents.add(answer)?;
        // No search finds a master.
        self.entries.add(Vec::new())?;
        self.next += 1;
        Ok(())
    }

    fn release(
        &mut self,
        release: answers::Release,
        words: words::Words,
    ) -> Result<(), BuildError> {
        let document = self.next;
        self.keys.number(Kind::Release, &release.id.to_be_bytes(), document);
        for barcode in &words.barcodes {
            self.keys.number(Kind::Barcode, barcode.as_bytes(), document);
        }
        for number in &words.catalog_numbers {
            self.keys.number(Kind::CatalogNumber, number.as_bytes(), document);
        }
        self.keys.words(Kind::Title, document, words.title);
        self.keys.words(Kind::Artist, document, words.artist);
        self.keys.words(Kind::TrackArtist, document, words.track_artist);
        self.keys.words(Kind::Label, document, words.label);
        self.documents.add(release.answer)?;
        self.entries.add(release.entry)?;
        self.next += 1;
        Ok(())
    }
}

/// Build the version in `version` from `dump`, keeping what the build needs
/// meanwhile in `work`.
pub(crate) fn build(dump: &Dump<'_>, work: &Path, mut version: Version) -> Result<(), BuildError> {
    let mut masters: HashMap<u32, Vec<u8>> = HashMap::new();
    let mut listed: HashMap<u32, people::Master> = HashMap::new();
    let make = |element: &Element| Ok((answers::master(element)?, people::master(element)?));
    read(dump.masters, "master", make, |made| {
        for (answer, master) in made {
            masters.insert(answer.0, answer.1);
            listed.insert(master.0, master.1);
        }
        Ok(())
    })?;
    tracing::info!(masters = masters.len(), "masters read");

    let mut artists: HashSet<u32> = HashSet::new();
    read(dump.artists, "artist", people::listed_id, |ids| {
        artists.extend(ids);
        Ok(())
    })?;
    let parts = work.join("parts");
    let mut spool = spool::Writer::create(&parts)?;
    let credits = work.join("credits");
    let mut gathered = people::Gathered::create(&credits)?;
    read(
        dump.releases,
        "release",
        |element| {
            let release = answers::release(element)?;
            Ok((release, words::words(element), people::credited(element, &artists)?))
        },
        |made| {
            made.iter().try_for_each(|(release, words, credited)| {
                // A master with no page lists its releases one by one.
                let master = match masters.contains_key(&release.master) {
                    true => release.master,
                    false => 0,
                };
                gathered.add(credited, master)?;
                spool.add(release, words)
            })
        },
    )?;
    spool.finish()?;
    drop(artists);
    let named = gathered.finish()?;
    tracing::info!("releases read");

    let mut writing = Writing {
        documents: version.documents(File::Documents),
        entries: version.documents(File::Entries),
        keys: Keys::default(),
        next: 0,
    };
    // Releases that name a master the dump of masters lacks, which has no
    // document for that reason.
    let mut unlisted = 0u64;
    let mut last = 0;
    for part in 0..spool::PARTS {
        for (release, words) in spool::take(&parts, part)? {
            if release.master != 0 && release.master != last {
                last = release.master;
                match masters.remove(&release.master) {
                    Some(answer) => writing.master(release.master, answer)?,
                    None => unlisted += 1,
                }
            }
            writing.release(release, words)?;
        }
    }
    files::remove(&parts)?;
    if unlisted > 0 {
        tracing::warn!(masters = unlisted, "releases name masters the dump of masters lacks");
    }

    // The masters the dump lists no release of.
    let mut rest: Vec<(u32, Vec<u8>)> = masters.into_iter().collect();
    rest.sort_unstable_by_key(|(id, _)| *id);
    for (id, answer) in rest {
        writing.master(id, answer)?;
    }
    let Writing { documents, entries, keys, .. } = writing;
    version.finish_documents(documents)?;
    version.finish_documents(entries)?;
    tracing::info!("documents written");
    version.finish_keys(keys, File::Keys, File::Lists)?;

    let lists = people::lists(&credits, &listed, &mut version)?;
    files::remove(&credits)?;
    drop(listed);
    tracing::info!("lists written");
    people::artists(dump.artists, work, named, lists, &mut version)?;
    tracing::info!("people written");
    version.finish()
}
