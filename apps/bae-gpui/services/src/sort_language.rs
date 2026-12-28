//! Tells core the language the app is shown in.

use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

use bae_gpui_bae_kit::{bridge_words::BridgeErrorDetails, strings::Strings, BridgeError};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, Entity, Task};

type Set = dyn Fn(String) -> Pin<Box<dyn Future<Output = Result<(), BridgeError>>>>;
type ShowError = dyn Fn(&BridgeError, &mut App);

/// Tells core the language the app is shown in, so the library orders titles, artists and composers
/// as readers of that language expect: when a library opens, and again after the language changes.
/// Core writes the new order whole or not at all, and one write is under way at a time, in order.
pub struct SortLanguage {
    set: Box<Set>,
    strings: Entity<Strings>,
    /// The language core was told last, none after a write of it failed. A queued write is not made
    /// once this is gone.
    told: Rc<RefCell<Option<String>>>,
    write: Option<Task<()>>,
    /// Where each write counts.
    unanswered: UnansweredCount,
    show_error: Rc<ShowError>,
}

impl SortLanguage {
    /// `told` is the language the library's open told core.
    pub fn new<F: Future<Output = Result<(), BridgeError>> + 'static>(
        set: impl Fn(String) -> F + 'static,
        strings: Entity<Strings>,
        told: String,
        unanswered: UnansweredCount,
        show_error: impl Fn(&BridgeError, &mut App) + 'static,
    ) -> Self {
        Self {
            set: Box::new(move |tag| Box::pin(set(tag))),
            strings,
            told: Rc::new(RefCell::new(Some(told))),
            write: None,
            unanswered,
            show_error: Rc::new(show_error),
        }
    }

    /// Tell core the language the app is shown in now, unless that is the one it was told last.
    pub fn apply(&mut self, cx: &App) {
        let tag = self.strings.read(cx).locales().device_language.id.to_string();
        if self.told.borrow().as_ref() == Some(&tag) {
            return;
        }
        self.told.replace(Some(tag.clone()));
        let told = Rc::downgrade(&self.told);
        let previous = self.write.take();
        let write = (self.set)(tag.clone());
        let show_error = self.show_error.clone();
        let mut command = self.unanswered.command();
        self.write = Some(cx.spawn(async move |cx| {
            if let Some(previous) = previous {
                previous.await;
            }
            if told.strong_count() == 0 {
                return;
            }
            let Err(error) = command.run(write).await else { return };
            match told.upgrade().filter(|told| told.borrow().as_ref() == Some(&tag)) {
                Some(told) => {
                    told.take();
                    cx.update(|cx| show_error(&error, cx));
                }
                // A newer language or a closed library has no alert to show this in.
                None => error.log_failure("Could not apply a replaced sort language"),
            }
        }));
    }

    /// Stop writing: a queued write is not made, and the task ends once the one under way has.
    pub fn close(self) -> Option<Task<()>> {
        self.write
    }
}
