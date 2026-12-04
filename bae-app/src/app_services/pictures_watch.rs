//! The pictures the sources of a person show, each with whether a picture kept
//! for the person copies it. The library answers the kept flags for the
//! addresses the sources gave, so the watch moves the library read to each new
//! list of addresses and answers once the library has answered for the list
//! the sources last gave.

use bae_catalogs::person_sources::SourcesSnapshot;
use bae_store::live_query::{CancellableLiveQuery, LiveQueryError};

use super::person_source_menus::SourcePictureSections;

/// The addresses the person's kept pictures are asked about, and for each
/// whether a picture kept for the person copies the source picture at it.
type KeptRead = CancellableLiveQuery<Vec<String>, Vec<(String, bool)>>;

/// The pulls of the pictures of the sources of a person, which end when
/// cancelled or dropped, and end the asks.
pub struct PicturesWatch {
    pulls: tokio::sync::Mutex<Pull>,
    kept: KeptRead,
    stop: bae_library::CancellationToken,
}

/// What a pull has seen of the sources and of the library.
struct Pull {
    snapshots: tokio::sync::watch::Receiver<SourcesSnapshot>,
    /// Whether every source has answered, so the snapshots change no more.
    snapshots_ended: bool,
    /// The addresses the library read was last moved to.
    asked: Vec<String>,
    /// The library's answer for `asked`, once it has given one.
    kept: Option<Vec<(String, bool)>>,
    /// Whether an input changed since the last pull answered.
    changed: bool,
}

impl PicturesWatch {
    /// The pulls of `snapshots`, which `stop` ends with the asks that publish
    /// them, together with `kept`, a library read that starts with no address.
    pub(super) fn new(
        mut snapshots: tokio::sync::watch::Receiver<SourcesSnapshot>,
        stop: bae_library::CancellationToken,
        kept: KeptRead,
    ) -> Self {
        snapshots.mark_changed();
        Self {
            pulls: tokio::sync::Mutex::new(Pull {
                snapshots,
                snapshots_ended: false,
                asked: Vec::new(),
                kept: None,
                changed: false,
            }),
            kept,
            stop,
        }
    }

    /// The next answer: the first once the library has answered for the
    /// addresses the sources gave, then one after each change of either.
    pub async fn next(&self) -> Result<SourcePictureSections, LiveQueryError> {
        let mut pull = self.pulls.lock().await;
        let pull = &mut *pull;
        loop {
            if pull.changed {
                if let Some(kept) = &pull.kept {
                    pull.changed = false;
                    return Ok(SourcePictureSections::of(&pull.snapshots.borrow(), kept));
                }
            }
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Err(LiveQueryError::Cancelled),
                changed = pull.snapshots.changed(), if !pull.snapshots_ended => {
                    pull.snapshots_ended = changed.is_err();
                    if changed.is_ok() {
                        pull.changed = true;
                        let addresses =
                            SourcePictureSections::addresses(&pull.snapshots.borrow());
                        if addresses != pull.asked {
                            self.kept.set(addresses.clone())?;
                            pull.asked = addresses;
                            pull.kept = None;
                        }
                    }
                }
                event = self.kept.next() => {
                    let event = event?;
                    // An answer for addresses the sources have since replaced
                    // is not shown: the answer for the new ones follows.
                    if event.request == pull.asked {
                        pull.kept = Some(event.result.map_err(LiveQueryError::Query)?);
                        pull.changed = true;
                    }
                }
            }
        }
    }

    /// End the pulls and the asks.
    pub fn cancel(&self) {
        self.stop.cancel();
    }
}

impl Drop for PicturesWatch {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}
