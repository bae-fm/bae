use std::{cell::Cell, future::Future, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{BridgeError, HeldWhileWriting};
use bae_gpui_bae_kit_store::UnansweredCommand;
use gpui::{App, Context};

use crate::settings_pane_parts::SettingsPaneParts;

/// What a control shows: the choice held while its setting's write runs, else `stored`.
pub(crate) fn held_or<V: Clone + PartialEq>(held: &Option<HeldWhileWriting<V>>, stored: V) -> V {
    held.as_ref().map_or(stored, |held| held.value().clone())
}

/// Counts the choices one pane makes of a setting, so that a write can ask whether a newer choice
/// replaced its own, also after the pane has closed.
#[derive(Default)]
pub(crate) struct SettingChoices(Rc<Cell<u64>>);

impl SettingChoices {
    /// Counts a new choice. The answer says whether a newer choice has replaced it.
    pub(crate) fn choose(&self) -> impl Fn() -> bool + 'static + use<> {
        let made = self.0.clone();
        let choice = made.get() + 1;
        made.set(choice);
        move || made.get() != choice
    }
}

/// The setting one of a pane's controls writes.
pub(crate) struct SettingWrite<P, V> {
    /// The choice the pane shows while a write of the setting has not returned.
    pub(crate) held: fn(&mut P) -> &mut Option<HeldWhileWriting<V>>,
    /// What the setting's read shows.
    pub(crate) stored: fn(&P, &App) -> V,
}

impl<P: 'static, V: Clone + PartialEq + 'static> SettingWrite<P, V> {
    /// [`Self::send`] for a write whose failure the window reports as `operation`'s.
    pub(crate) fn save(
        self,
        pane: &mut P,
        chosen: V,
        operation: &'static str,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        parts: &SettingsPaneParts,
        cx: &mut Context<P>,
    ) {
        let report = parts.report.clone();
        let failed = move |error: &BridgeError, cx: &mut App| report(operation, error, cx);
        self.send(pane, chosen, parts.command(), write, failed, cx);
    }

    /// Sends `write`, which saves `chosen`. The pane shows `chosen` until each write of the
    /// setting has returned, then what the setting's read shows. A write runs, and hands its
    /// failure to `failed`, also after the pane has closed.
    pub(crate) fn send<E: 'static>(
        self,
        pane: &mut P,
        chosen: V,
        mut sent: UnansweredCommand,
        write: impl Future<Output = Result<(), E>> + 'static,
        failed: impl FnOnce(&E, &mut App) + 'static,
        cx: &mut Context<P>,
    ) {
        let Self { held, stored } = self;
        HeldWhileWriting::start(held(pane), chosen);
        cx.spawn(async move |pane, cx| {
            if let Err(error) = sent.run(write).await {
                cx.update(|cx| failed(&error, cx));
            }
            // A closed pane has no choice left to release.
            pane.update_unless_released(cx, |pane, cx| {
                let stored = stored(pane, cx);
                // The control already shows a choice that the read has answered.
                if HeldWhileWriting::release(held(pane), &stored) {
                    cx.notify();
                }
            });
            drop(sent);
        })
        .detach();
        cx.notify();
    }
}
