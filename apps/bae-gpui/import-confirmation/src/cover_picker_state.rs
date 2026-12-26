//! Saving the cover picked, one save at a time.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
};
use bae_gpui_bae_kit_services::ImportAnswer;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, Context, Entity, EventEmitter};

/// The save went through, which closes the picker.
pub struct CoverSaved;

/// Whether a save of the cover picked runs, and why the last one failed. A save runs on after
/// its picker closes.
pub struct CoverPickerState {
    saving: bool,
    error: Option<DisplayError>,
    unanswered: UnansweredCount,
    strings: Entity<Strings>,
}

impl EventEmitter<CoverSaved> for CoverPickerState {}

impl CoverPickerState {
    pub fn new(unanswered: UnansweredCount, strings: Entity<Strings>) -> Self {
        Self { saving: false, error: None, unanswered, strings }
    }

    pub fn is_saving(&self) -> bool {
        self.saving
    }

    pub fn error(&self) -> Option<&DisplayError> {
        self.error.as_ref()
    }

    /// Save with `apply`, unless a save runs. `closed` gets why a save failed when the picker
    /// closed before it did.
    pub fn save(
        &mut self,
        apply: impl FnOnce(&mut App) -> ImportAnswer<()>,
        closed: impl FnOnce(DisplayError, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.saving {
            return;
        }
        self.saving = true;
        self.error = None;
        let apply = apply(cx);
        let mut command = self.unanswered.command();
        let strings = self.strings.clone();
        cx.spawn(async move |state, cx| {
            let answer = command.run(apply).await;
            cx.update(|cx| match answer {
                Ok(()) => {
                    let settled = state.update(cx, |state, cx| {
                        state.saving = false;
                        cx.emit(CoverSaved);
                        cx.notify();
                    });
                    if settled.is_err() {
                        tracing::debug!("The cover picker closed before its save ended");
                    }
                }
                Err(error) => {
                    tracing::error!("Changing the cover failed: {error}");
                    let strings = strings.read(cx);
                    let failure = error.display_error(strings).map(|failure| {
                        failure.rewording(|line| {
                            text!(strings, Localizable, "Could not change the cover: %@", line)
                                .into_owned()
                        })
                    });
                    let settled = state.update(cx, |state, cx| {
                        state.saving = false;
                        state.error.clone_from(&failure);
                        cx.notify();
                    });
                    // A cancelled save has nothing to say.
                    if let (Err(_), Some(failure)) = (settled, failure) {
                        closed(failure, cx);
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
}
