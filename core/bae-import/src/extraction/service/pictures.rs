//! How an extraction comes by what a folder's pictures say: read before, to be
//! read by the check of its answer, or read now.

use super::ExtractionServiceInner;
use crate::extraction::analyzer::ArtworkAnalyzer;
use crate::extraction::candidate_text::{Source, SourcedLine};
use crate::extraction::fast_pass::ArtworkImage;
use crate::extraction::pool::Pool;
use bae_identify::signals::{BarcodeSignal, Signals, SourcedValue, TextOrigin, TextSignal};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

/// What an extraction does with a folder's pictures that bae has not read.
pub enum Pictures {
    /// The run answers the folder without them, and says they are unread.
    Defer,
    /// The run is the check of such an answer: it reads them.
    Check {
        /// Dropped once each picture has been handed to the reader, or the
        /// extraction is over.
        handed_out: oneshot::Sender<()>,
    },
}

#[cfg(test)]
impl Pictures {
    /// A run that reads the pictures, for a test that asks what they say.
    pub(crate) fn read_for_test() -> Self {
        Self::Check { handed_out: oneshot::channel().0 }
    }
}

/// A check's reading of a folder's pictures.
pub(super) struct CheckReading {
    /// See [`Pictures::Check`]; `None` once every picture is handed out.
    handed_out: Option<oneshot::Sender<()>>,
    /// The folders the check reads.
    folders: Vec<PathBuf>,
}

impl CheckReading {
    pub(super) fn new(handed_out: oneshot::Sender<()>, folders: Vec<PathBuf>) -> Self {
        Self { handed_out: Some(handed_out), folders }
    }

    /// Say that each picture has been handed to the reader.
    pub(super) fn all_handed_out(&mut self) {
        self.handed_out = None;
    }

    /// Why one of the folders can't be reached, if one can't, asked once the
    /// reading is over.
    pub(super) async fn out_of_reach(self, inner: &ExtractionServiceInner) -> Option<String> {
        out_of_reach(inner, self.folders).await
    }
}

/// The platform's reader, once the app has registered it; `None` once `token`
/// is cancelled first.
pub(super) async fn awaited_reader(
    inner: &ExtractionServiceInner,
    token: &CancellationToken,
) -> Option<Arc<dyn ArtworkAnalyzer>> {
    let mut reader = inner.reader.subscribe();
    tokio::select! {
        () = token.cancelled() => None,
        known = reader.wait_for(Option::is_some) => {
            known.expect("the extraction service holds the reader's channel").clone()
        }
    }
}

/// What a folder's pictures say, as the clues stored with an earlier answer
/// keep it. A later run takes this from them and reads the rest of the folder
/// as it is now.
pub(super) struct PictureClues {
    barcodes: Vec<SourcedValue>,
    lines: Vec<String>,
}

impl PictureClues {
    /// Out of `stored`, the folder's pictures being `images`; `None` when
    /// reading what they say failed.
    pub(super) fn of_stored(stored: Signals, images: &[ArtworkImage]) -> Option<Self> {
        let failed = matches!(stored.pane.barcode, BarcodeSignal::Failed { .. })
            || matches!(stored.pane.text, TextSignal::Failed { .. });
        if failed {
            return None;
        }
        let read_off_a_picture = |barcode: &SourcedValue| {
            let origin = barcode.origin_path.as_deref();
            origin.is_some_and(|origin| images.iter().any(|image| image.file_id() == Some(origin)))
        };
        Some(Self {
            barcodes: stored
                .pane
                .barcode
                .codes()
                .iter()
                .filter(|b| read_off_a_picture(b))
                .cloned()
                .collect(),
            lines: stored
                .text_pool
                .into_iter()
                .filter(|line| line.origin == TextOrigin::Artwork)
                .map(|line| line.text)
                .collect(),
        })
    }

    /// Add what the pictures say to what this pass has gathered, where reading
    /// them would have added it.
    pub(super) fn add_to(self, barcodes: &mut Vec<SourcedValue>, pool: &mut Pool) {
        barcodes.extend(self.barcodes);
        // Each stored line is of one picture, and no line is stored twice for
        // one, so each stands for itself.
        for (place, text) in self.lines.into_iter().enumerate() {
            let path = PathBuf::from(place.to_string());
            pool.push(SourcedLine::new(Source::Artwork { path }, text));
        }
    }
}

/// Why one of the candidate's `folders` can't be reached, or `None` when each
/// can. A check that reads over a drive that
/// went away would answer from fewer clues than the folder has, so it asks
/// before it keeps an answer.
pub(super) async fn out_of_reach(
    inner: &ExtractionServiceInner,
    folders: Vec<PathBuf>,
) -> Option<String> {
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: asks whether the person's folder can still be reached"
    )]
    let reach = move || {
        folders.iter().find_map(|folder| {
            let error = std::fs::metadata(folder).err()?;
            Some(format!("{}: {error}", folder.display()))
        })
    };
    match inner.diagnostics.blocking("check a folder is within reach", reach).await {
        Ok(unreached) => unreached,
        Err(failed) => Some(inner.diagnostics.bug(failed).to_string()),
    }
}
