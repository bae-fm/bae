use std::{collections::BTreeSet, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeError, BridgeImportListRequest, BridgeSelectionActionFailure,
    BridgeSelectionActionProgress, BridgeSelectionSummary, CancellableTaskSlot,
};
use bae_gpui_bae_kit_services::{
    answer_command, CommandAnswer, ImportAnswer, ImportErrorReporter, ImportKeys, ImportListHandle,
    ImportSelectionQuery,
};
use bae_gpui_bae_kit_store::{
    await_answer, Delivery, LatestFeed, LatestStream, ScreenSubscription, SubscriptionEnd,
    UnansweredCount,
};
use gpui::{App, Context, Modifiers, Task};

use crate::commit_fields::FieldNotStored;

/// How a press or an arrow key on a row changes the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionGesture {
    /// Select the row alone.
    Replace,
    /// Add the row, or take it out.
    Toggle,
    /// Select the range from the row picked last without Shift to the row.
    Extend,
}

impl From<Modifiers> for SelectionGesture {
    fn from(modifiers: Modifiers) -> Self {
        if modifiers.control {
            Self::Toggle
        } else if modifiers.shift {
            Self::Extend
        } else {
            Self::Replace
        }
    }
}

/// Where a Shift gesture's range starts, and what the range from there selected last.
struct ShiftRange {
    /// The release picked last without Shift.
    anchor: Vec<u8>,
    /// The releases the last Shift gesture selected from `anchor`, which the next one's range
    /// replaces.
    selected: ImportKeys,
}

impl ShiftRange {
    fn at(anchor: Vec<u8>) -> Self {
        Self { anchor, selected: Vec::new() }
    }
}

pub struct RunningSelectionAction {
    pub action: BridgeCandidateAction,
    pub progress: LatestStream<BridgeSelectionActionProgress>,
    _feed: LatestFeed<BridgeSelectionActionProgress>,
}

struct Command {
    action: Option<RunningSelectionAction>,
    _task: Task<()>,
}

enum SelectionResult {
    Select(ImportKeys),
    Combined(Vec<u8>),
    Failures(Vec<BridgeSelectionActionFailure>),
}

/// The keys the person keeps selected, including rows that move out of the list.
pub struct ImportSelection {
    list: Rc<ImportListHandle>,
    count: UnansweredCount,
    report: ImportErrorReporter,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    request: Option<BridgeImportListRequest>,
    keys: BTreeSet<Vec<u8>>,
    shift: Option<ShiftRange>,
    summary: Option<BridgeSelectionSummary>,
    query: Option<ImportSelectionQuery>,
    read: ScreenSubscription,
    /// The read of the keys that Select All or a Shift gesture selects.
    keys_read: CancellableTaskSlot,
    command: Option<Command>,
    failures: Vec<BridgeSelectionActionFailure>,
}

impl ImportSelection {
    pub fn new(
        list: Rc<ImportListHandle>,
        count: UnansweredCount,
        report: ImportErrorReporter,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            list,
            count,
            report,
            on_cancel_error: Rc::new(on_cancel_error),
            request: None,
            keys: BTreeSet::new(),
            shift: None,
            summary: None,
            query: None,
            read: ScreenSubscription::default(),
            keys_read: CancellableTaskSlot::default(),
            command: None,
            failures: Vec::new(),
        }
    }

    pub fn keys(&self) -> &BTreeSet<Vec<u8>> {
        &self.keys
    }

    pub fn summary(&self) -> Option<&BridgeSelectionSummary> {
        self.summary.as_ref()
    }

    pub fn running(&self) -> Option<&RunningSelectionAction> {
        self.command.as_ref()?.action.as_ref()
    }

    pub fn is_running(&self) -> bool {
        self.command.is_some()
    }

    pub fn failures(&self) -> &[BridgeSelectionActionFailure] {
        &self.failures
    }

    pub fn open(&mut self, cx: &mut Context<Self>) -> Result<(), BridgeError> {
        if self.read.is_running() {
            return Ok(());
        }
        let query = (self.list.selection)();
        (query.set_selected)(self.byte_ordered_keys())?;
        let on_cancel_error = self.on_cancel_error.clone();
        self.read.start_with_context(
            query.values.clone(),
            &self.count,
            cx,
            |selection, answer, cx| match answer {
                Ok(summary) if selection.summary.as_ref() != Some(&summary) => {
                    selection.summary = Some(summary);
                    Delivery::Changed
                }
                Ok(_) => Delivery::Unchanged,
                Err(error) => {
                    (selection.report)(error, cx);
                    Delivery::Unchanged
                }
            },
            |selection| selection.query = None,
            move |error| on_cancel_error(error),
        );
        self.query = Some(query);
        Ok(())
    }

    pub fn show_request(&mut self, request: BridgeImportListRequest) {
        if self.request.as_ref() != Some(&request) {
            self.keys_read.cancel();
            self.request = Some(request);
        }
    }

    pub fn suspend(&mut self, cx: &mut Context<Self>) -> SubscriptionEnd {
        self.keys_read.cancel();
        self.cancel_action(cx);
        self.request = None;
        self.query = None;
        self.summary = None;
        cx.notify();
        self.read.stop()
    }

    /// Selects `keys` alone, and answers whether the selection took them: core can refuse them,
    /// which the selection reports.
    pub fn select_only(&mut self, keys: BTreeSet<Vec<u8>>, cx: &mut Context<Self>) -> bool {
        self.keys_read.cancel();
        let shift = match keys.first() {
            Some(key) if keys.len() == 1 => Some(ShiftRange::at(key.clone())),
            Some(_) | None => None,
        };
        self.replace(keys, shift, cx)
    }

    /// Change the selection as `gesture` on the release at `key` does.
    pub fn pick(&mut self, key: Vec<u8>, gesture: SelectionGesture, cx: &mut Context<Self>) {
        match gesture {
            SelectionGesture::Replace => {
                self.select_only([key].into(), cx);
            }
            SelectionGesture::Toggle => {
                self.keys_read.cancel();
                let mut keys = self.keys.clone();
                if !keys.remove(&key) {
                    keys.insert(key.clone());
                }
                self.replace(keys, Some(ShiftRange::at(key)), cx);
            }
            SelectionGesture::Extend => self.extend(key, cx),
        }
    }

    /// Select the releases core lists from the Shift range's anchor to `key`, in place of those
    /// the range selected before. With no anchor, the range starts at `key`.
    fn extend(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
        let anchor = match &self.shift {
            Some(shift) => shift.anchor.clone(),
            None => key.clone(),
        };
        match self.request() {
            Ok(request) => {
                let answer = (self.list.keys_between)(request, anchor.clone(), key);
                self.read_keys(answer, cx, move |selection, range, cx| {
                    let mut keys = selection.keys.clone();
                    if let Some(shift) = &selection.shift {
                        for key in &shift.selected {
                            keys.remove(key);
                        }
                    }
                    keys.extend(range.iter().cloned());
                    selection.replace(keys, Some(ShiftRange { anchor, selected: range }), cx);
                });
            }
            Err(error) => (self.report)(error, cx),
        }
    }

    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        match self.request() {
            Ok(request) => {
                let answer = (self.list.keys)(request);
                self.read_keys(answer, cx, |selection, keys, cx| {
                    selection.replace(keys.into_iter().collect(), None, cx);
                });
            }
            Err(error) => (self.report)(error, cx),
        }
    }

    /// Take the keys a change of view hid out of the selection.
    pub fn remove(&mut self, removed: &[Vec<u8>], cx: &mut Context<Self>) {
        if removed.is_empty() {
            return;
        }
        self.keys_read.cancel();
        let mut keys = self.keys.clone();
        for key in removed {
            keys.remove(key);
        }
        let shift = self.shift.take().filter(|shift| !removed.contains(&shift.anchor));
        self.replace(keys, shift, cx);
    }

    pub fn source_folders(&self) -> Result<ImportAnswer<ImportKeys>, BridgeError> {
        Ok((self.list.selection_source_folders)(self.request()?, self.byte_ordered_keys()))
    }

    /// Reads the selected folders as one release once `before` stores the field, selects it, and hands its
    /// key to `combined`.
    pub fn combine(
        &mut self,
        before: Task<Result<(), FieldNotStored>>,
        combined: impl FnOnce(Vec<u8>, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.start(None, before, combined, cx, |list, request, keys| {
            let command = (list.combine_selection)(request, keys);
            Box::pin(async move { command.await.map(SelectionResult::Combined) })
        });
    }

    /// Reads the selected release as the releases it is made of once `before` stores the field, and selects
    /// them.
    pub fn separate(&mut self, before: Task<Result<(), FieldNotStored>>, cx: &mut Context<Self>) {
        self.start(
            None,
            before,
            |_, _| {},
            cx,
            |list, request, keys| {
                let command = (list.separate_selection)(request, keys);
                Box::pin(async move { command.await.map(SelectionResult::Select) })
            },
        );
    }

    /// Runs `action` over the selected rows that offer it once `before` stores the field.
    pub fn run(
        &mut self,
        action: BridgeCandidateAction,
        before: Task<Result<(), FieldNotStored>>,
        cx: &mut Context<Self>,
    ) {
        self.start(
            Some(action),
            before,
            |_, _| {},
            cx,
            move |list, request, keys| {
                let command = (list.run_selection_action)(request, action, keys);
                Box::pin(async move { command.await.map(SelectionResult::Failures) })
            },
        );
    }

    pub fn cancel_action(&mut self, cx: &mut Context<Self>) {
        if self.command.take().is_some() {
            cx.notify();
        }
    }

    /// Hand the keys `answer` reads to `take`, in place of any read of keys on its way.
    fn read_keys(
        &mut self,
        answer: ImportAnswer<ImportKeys>,
        cx: &mut Context<Self>,
        take: impl FnOnce(&mut Self, ImportKeys, &mut Context<Self>) + 'static,
    ) {
        self.keys_read.replace(|| {
            answer_command(&self.count, answer, cx, move |selection, answer, cx| match answer {
                CommandAnswer::Returned(keys) => take(selection, keys, cx),
                CommandAnswer::Failed(error) => (selection.report)(error, cx),
            })
        });
    }

    fn replace(
        &mut self,
        keys: BTreeSet<Vec<u8>>,
        shift: Option<ShiftRange>,
        cx: &mut Context<Self>,
    ) -> bool {
        if keys == self.keys {
            self.shift = shift;
            return true;
        }
        if let Some(query) = &self.query {
            if let Err(error) = (query.set_selected)(keys.iter().cloned().collect()) {
                (self.report)(error, cx);
                return false;
            }
            self.read.expect_answer(&self.count);
        }
        self.keys = keys;
        self.shift = shift;
        cx.notify();
        true
    }

    fn request(&self) -> Result<BridgeImportListRequest, BridgeError> {
        self.request.clone().ok_or_else(|| BridgeError::internal("The import list is not open"))
    }

    fn byte_ordered_keys(&self) -> ImportKeys {
        self.keys.iter().cloned().collect()
    }

    fn start(
        &mut self,
        action: Option<BridgeCandidateAction>,
        before: Task<Result<(), FieldNotStored>>,
        combined: impl FnOnce(Vec<u8>, &mut App) + 'static,
        cx: &mut Context<Self>,
        run: impl FnOnce(
            &ImportListHandle,
            BridgeImportListRequest,
            ImportKeys,
        ) -> ImportAnswer<SelectionResult>,
    ) {
        if self.command.is_some() {
            return;
        }
        let request = match self.request() {
            Ok(request) => request,
            Err(error) => {
                (self.report)(error, cx);
                return;
            }
        };
        let action = action.map(|action| {
            let (progress, feed) = (self.list.selection_action_progress)(self.report.clone(), cx);
            RunningSelectionAction { action, progress, _feed: feed }
        });
        let command = run(&self.list, request, self.byte_ordered_keys());
        let task = answer_command(
            &self.count,
            async move {
                Ok(match await_answer(before).await {
                    Ok(()) => command.await,
                    Err(not_stored) => Err(not_stored.into()),
                })
            },
            cx,
            move |selection, answer, cx| {
                selection.command = None;
                match answer {
                    CommandAnswer::Returned(Ok(SelectionResult::Select(keys))) => {
                        selection.select_only(keys.into_iter().collect(), cx);
                    }
                    CommandAnswer::Returned(Ok(SelectionResult::Combined(release))) => {
                        selection.select_only([release.clone()].into(), cx);
                        combined(release, cx);
                    }
                    CommandAnswer::Returned(Ok(SelectionResult::Failures(failures))) => {
                        selection.failures = failures;
                    }
                    CommandAnswer::Returned(Err(
                        BridgeError::Cancelled | BridgeError::ShuttingDown,
                    )) => {}
                    CommandAnswer::Returned(Err(error)) | CommandAnswer::Failed(error) => {
                        (selection.report)(error, cx);
                    }
                }
                cx.notify();
            },
        );
        self.failures.clear();
        self.command = Some(Command { action, _task: task });
        cx.notify();
    }
}
