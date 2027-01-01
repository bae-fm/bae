use bae_gpui_bae_kit::BridgeKeptLibrary;
use gpui::Context;

/// Whether this computer keeps the open library, and how it serves it, as core last said. The
/// value subscription alone writes it.
#[derive(Default)]
pub struct KeptLibraryStore {
    /// `None` before core's first word.
    kept: Option<BridgeKeptLibrary>,
}

impl KeptLibraryStore {
    pub fn kept(&self) -> Option<&BridgeKeptLibrary> {
        self.kept.as_ref()
    }

    pub fn apply(&mut self, kept: BridgeKeptLibrary, cx: &mut Context<Self>) {
        if self.kept.as_ref() != Some(&kept) {
            self.kept = Some(kept);
            cx.notify();
        }
    }
}
