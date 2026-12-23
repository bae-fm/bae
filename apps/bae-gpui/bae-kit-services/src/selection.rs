use std::{collections::BTreeSet, future::Future};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Pixels};

use crate::{answer_command, CancellableTaskSlot, CommandAnswer, ListAnchor};

/// The entry at one end of a range, including its artist when the grid groups by artist.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AlbumCard {
    pub album_id: String,
    pub section_id: Option<String>,
}

impl AsRef<str> for AlbumCard {
    fn as_ref(&self) -> &str {
        &self.album_id
    }
}

pub type AlbumGridSelection = RangeSelection<AlbumCard>;
pub type PickedTracks = RangeSelection<String>;

/// Membership survives window eviction. A later edit supersedes a pending range.
pub struct RangeSelection<Anchor> {
    ids: BTreeSet<String>,
    anchor: Option<Anchor>,
    range: CancellableTaskSlot,
}

impl<Anchor> Default for RangeSelection<Anchor> {
    fn default() -> Self {
        Self { ids: BTreeSet::new(), anchor: None, range: CancellableTaskSlot::default() }
    }
}

impl<Anchor: AsRef<str> + Clone + 'static> RangeSelection<Anchor> {
    pub fn ids(&self) -> &BTreeSet<String> {
        &self.ids
    }

    pub fn anchor(&self) -> Option<&Anchor> {
        self.anchor.as_ref()
    }

    pub fn set(&mut self, card: Anchor, selected: bool, cx: &mut Context<Self>) {
        self.range.cancel();
        let changed = if selected {
            self.ids.insert(card.as_ref().to_owned())
        } else {
            self.ids.remove(card.as_ref())
        };
        self.anchor = Some(card);
        if changed {
            cx.notify();
        }
    }

    /// Pick the entry when it isn't picked, or unpick it.
    pub fn toggle(&mut self, card: Anchor, cx: &mut Context<Self>) {
        let selected = !self.ids.contains(card.as_ref());
        self.set(card, selected, cx);
    }

    pub fn extend<F: Future<Output = Result<Vec<String>, BridgeError>> + 'static>(
        &mut self,
        target: Anchor,
        read: impl FnOnce(Anchor, Anchor) -> F,
        count: &UnansweredCount,
        on_error: impl FnOnce(BridgeError, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(anchor) = self.anchor.clone() else {
            self.set(target, true, cx);
            return;
        };
        self.range.replace(|| {
            answer_command(count, read(anchor, target), cx, move |selection, answer, cx| {
                match answer {
                    CommandAnswer::Returned(ids) => {
                        let before = selection.ids.len();
                        selection.ids.extend(ids);
                        if selection.ids.len() != before {
                            cx.notify();
                        }
                    }
                    CommandAnswer::Failed(error) => on_error(error, cx),
                }
            })
        });
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.range.cancel();
        self.anchor = None;
        if !self.ids.is_empty() {
            self.ids.clear();
            cx.notify();
        }
    }

    pub fn remove_missing(&mut self, gone: &[String], cx: &mut Context<Self>) {
        let before = self.ids.len();
        for id in gone {
            self.ids.remove(id);
        }
        if self.anchor.as_ref().is_some_and(|anchor| gone.iter().any(|id| id == anchor.as_ref())) {
            self.anchor = None;
            self.range.cancel();
        }
        if before != self.ids.len() {
            self.range.cancel();
            cx.notify();
        }
    }

    /// Menus and drags use the picked set when the pointed row belongs to it.
    pub fn targets(&self, pointed: &str) -> Vec<String> {
        if self.ids.contains(pointed) {
            self.ids.iter().cloned().collect()
        } else {
            vec![pointed.to_owned()]
        }
    }
}

#[derive(Default)]
pub struct KeptScroll<Id> {
    pub anchor: Option<ListAnchor<Id>>,
    pub offset: Pixels,
}

#[derive(Default)]
pub struct HeaderCollapse(f32);

impl HeaderCollapse {
    pub fn progress(&self) -> f32 {
        self.0
    }

    /// Returns the progress to apply in this scroll frame if it changed.
    pub fn update(&mut self, offset: Pixels) -> Option<f32> {
        let progress = (f32::from(offset) / 64.0).clamp(0.0, 1.0);
        if progress == self.0 {
            return None;
        }
        self.0 = progress;
        Some(progress)
    }
}
