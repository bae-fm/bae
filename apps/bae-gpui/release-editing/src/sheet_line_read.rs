//! The live read of what the FILE line that an open menu lists can play from.

use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeError, BridgeSheetLineId, BridgeSheetLineOptions};
use bae_gpui_bae_kit_services::KeyedDetailReader;
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_bae_kit_views::{PresentationId, Presentations};
use bae_gpui_services::desktop_subscriptions::ImportSelectionObservation;
use gpui::{Context, Entity, Subscription};

use crate::import_mapping_actions::TakeSheetLineAnswer;

/// The menu that asked for the read, the line it lists, and what takes the answers.
struct Asked {
    menu: PresentationId,
    line: BridgeSheetLineId,
    take: TakeSheetLineAnswer,
}

/// The read of one FILE line's choices for one open menu. The read moves to the line that the
/// menu lists next, and ends as the menu closes.
pub(crate) struct SheetLineRead {
    pane: Entity<ImportSelectionObservation>,
    /// Counts the read until it answers.
    unanswered: UnansweredCount,
    /// Takes the failure to cancel the read.
    cancel_failed: Rc<dyn Fn(BridgeError)>,
    reader: KeyedDetailReader<BridgeSheetLineId, BridgeSheetLineOptions>,
    asked: Option<Asked>,
    _stack_changes: Subscription,
}

impl SheetLineRead {
    /// `pane` opens the read, and `stack` holds the window's menus.
    pub(crate) fn new(
        stack: Entity<Presentations>,
        pane: Entity<ImportSelectionObservation>,
        unanswered: UnansweredCount,
        cx: &mut Context<Self>,
    ) -> Self {
        let changes = cx.observe(&stack, |read, stack, cx| {
            if read.asked.as_ref().is_some_and(|asked| !stack.read(cx).is_open(asked.menu)) {
                read.close();
            }
        });
        let cancel_failed = pane.read(cx).cancel_failed();
        Self {
            pane,
            unanswered,
            cancel_failed,
            reader: KeyedDetailReader::default(),
            asked: None,
            _stack_changes: changes,
        }
    }

    /// Reads the choices of `line`, which the open menu `menu` lists, and hands `take` each
    /// answer. A menu asks again for the line it asked for last only after a failure, which
    /// starts a new read.
    pub(crate) fn read(
        &mut self,
        menu: PresentationId,
        line: BridgeSheetLineId,
        take: TakeSheetLineAnswer,
        cx: &mut Context<Self>,
    ) -> Result<(), BridgeError> {
        if self.asked.as_ref().is_some_and(|asked| asked.menu != menu || asked.line == line) {
            self.close();
        }
        self.asked = Some(Asked { menu, line: line.clone(), take });
        let (pane, cancel_failed) = (&self.pane, self.cancel_failed.clone());
        self.reader.show_with_context(
            line,
            |id| pane.read(cx).sheet_line_choices(id.clone()),
            &self.unanswered,
            cx,
            |read: &mut Self, id, answer, cx| {
                let Some(asked) = &read.asked else { return Delivery::Stale };
                (asked.take)(id.file_reference, answer, cx);
                Delivery::Changed
            },
            move |error| cancel_failed(error),
        )
    }

    fn close(&mut self) {
        self.asked = None;
        drop(self.reader.close());
    }
}
