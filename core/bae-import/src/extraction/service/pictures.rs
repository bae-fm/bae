//! How an extraction comes by what a folder's pictures say: read before, to be
//! read by the check of its answer, or read now.

use super::{ArtworkImage, ExtractionServiceInner, FastPass};
use crate::extraction::analyzer::ArtworkAnalyzer;
use bae_identify::signals::{
    ArtworkScan, BarcodeSignal, DiscIdSignal, Signals, TextSignal,
};
use bae_identify::signals::AudioFacts;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use super::SignalsSnapshot;

/// Whether the platform reads pictures, known when the library opens. An app
/// registers its reader once the library is open, so a platform that has one
/// is told apart from a platform that has none before the reader is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformPictureReader {
    /// The app registers one.
    RegisteredByApp,
    /// The platform has none, and pictures are no source.
    Absent,
}

/// The platform's picture reader, as far as it is known.
#[derive(Clone)]
pub(super) enum Reader {
    /// The app has yet to register it.
    Awaited,
    Absent,
    Registered(Arc<dyn ArtworkAnalyzer>),
}

impl From<PlatformPictureReader> for Reader {
    fn from(platform: PlatformPictureReader) -> Self {
        match platform {
            PlatformPictureReader::RegisteredByApp => Self::Awaited,
            PlatformPictureReader::Absent => Self::Absent,
        }
    }
}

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

/// The platform's reader, once the app has registered it; `None` where the
/// platform has none, or once `token` is cancelled.
pub(super) async fn awaited_reader(
    inner: &ExtractionServiceInner,
    token: &CancellationToken,
) -> Option<Arc<dyn ArtworkAnalyzer>> {
    let mut reader = inner.reader.subscribe();
    let known = tokio::select! {
        () = token.cancelled() => return None,
        known = reader.wait_for(|reader| !matches!(reader, Reader::Awaited)) => {
            known.expect("the extraction service holds the reader's channel").clone()
        }
    };
    match known {
        Reader::Registered(analyzer) => Some(analyzer),
        Reader::Absent | Reader::Awaited => None,
    }
}

/// The snapshot an earlier answer's stored clues give, when they include what
/// the folder's pictures say and none of them failed; the audio is what this
/// pass measured.
pub(super) fn of_stored_clues(
    stored: Signals,
    audio: AudioFacts,
    images: &[ArtworkImage],
) -> Option<SignalsSnapshot> {
    let failed = matches!(stored.pane.disc_id, DiscIdSignal::Failed { .. })
        || matches!(stored.pane.barcode, BarcodeSignal::Failed { .. })
        || matches!(stored.pane.text, TextSignal::Failed { .. });
    if failed {
        return None;
    }
    let artwork = match images.len() {
        0 => ArtworkScan::Absent,
        total => ArtworkScan::Done { total: total as u32 },
    };
    Some(SignalsSnapshot { signals: stored, audio, artwork })
}

/// Whether each folder of the candidate and each of its pictures can still be
/// reached. A check that reads over a drive that went away would answer from
/// fewer clues than the folder has, so it asks before it keeps an answer.
pub(super) async fn within_reach(inner: &ExtractionServiceInner, paths: Vec<PathBuf>) -> bool {
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: asks whether the person's folder can still be reached"
    )]
    let reach = move || paths.iter().all(|path| std::fs::metadata(path).is_ok());
    match inner.diagnostics.blocking("check a folder is within reach", reach).await {
        Ok(reached) => reached,
        Err(failed) => {
            inner.diagnostics.panicked(failed);
            false
        }
    }
}

/// The paths of the pictures a pass would read from the folder.
pub(super) fn picture_paths(fast: &FastPass) -> Vec<PathBuf> {
    fast.artwork
        .iter()
        .filter_map(|image| match image {
            ArtworkImage::OnDisk { path, .. } => Some(path.clone()),
            ArtworkImage::Library { .. } => None,
        })
        .collect()
}
