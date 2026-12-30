//! The pictures a pass keeps of the tracks it has read, and the wait that
//! bounds them.
//!
//! A release's draft takes the pictures its tracks embed, which the walk read
//! and which the draft is seeded from a few releases behind it. A pass keeps
//! them until the write of the items that hold those tracks, one copy of the
//! bytes for the tracks that embed the same picture. A later release that
//! takes the same tracks reads them from the rows that write stored.

use crate::file_tag_snapshot::{EmbeddedPictureFact, FilePictureFact, TagPictureRead};
use std::collections::HashMap;

/// How many bytes of pictures a pass that stores items as it reads keeps
/// before its walk waits: the walk starts the tracks of a further release once
/// the pass keeps no more, or once every item it handed over is stored. It
/// finishes a release it has started, so one release can keep more.
pub const HELD_COVER_BYTES: usize = 64 * 1024 * 1024;

/// One copy of each picture that a track the pass keeps pictures for embeds,
/// by its hash, with how many places in those tracks' tags hold it.
#[derive(Default)]
pub(super) struct Covers {
    pictures: HashMap<String, (EmbeddedPictureFact, usize)>,
    bytes: usize,
}

impl Covers {
    /// Keep the pictures one track's tags embed, and say which they are.
    pub(super) fn keep(&mut self, read: Vec<TagPictureRead>) -> Vec<FilePictureFact> {
        read.into_iter()
            .map(|read| {
                let place = read.in_file();
                let bytes = read.picture.data.len();
                let (_, held) = self.pictures.entry(place.hash.clone()).or_insert_with(|| {
                    self.bytes += bytes;
                    (read.picture, 0)
                });
                *held += 1;
                place
            })
            .collect()
    }

    /// Let go of one track's pictures, which [`Self::keep`] said.
    pub(super) fn release(&mut self, places: &[FilePictureFact]) {
        for place in places {
            let (picture, held) =
                self.pictures.get_mut(&place.hash).expect("a kept track's picture is kept");
            *held -= 1;
            if *held == 0 {
                self.bytes -= picture.data.len();
                self.pictures.remove(&place.hash);
            }
        }
    }

    /// The picture of `hash`, which a track the pass keeps pictures for embeds.
    pub(super) fn picture(&self, hash: &str) -> &EmbeddedPictureFact {
        &self.pictures.get(hash).expect("a kept track's picture is kept").0
    }

    pub(super) fn bytes(&self) -> usize {
        self.bytes
    }
}
