use std::{collections::BTreeSet, future::Future};

use bae_gpui_bae_kit::{BridgeError, CancellableTaskSlot};
use bae_gpui_bae_kit_services::{answer_command, AlbumCard, CommandAnswer};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::Context;

pub type AlbumGridSelection = RangeSelection<AlbumCard>;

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
