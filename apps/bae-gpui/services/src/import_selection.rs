use std::{collections::BTreeSet, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_candidate_key_text,
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::AppBug,
    strings::Strings,
    BridgeCandidateAction, BridgeError, BridgeImportListRequest, BridgeSelectionActionFailure,
    BridgeSelectionActionProgress, BridgeSelectionSummary,
};
use bae_gpui_bae_kit_services::{
    answer_command, CommandAnswer, ImportAnswer, ImportErrorReporter, ImportKeys, ImportListHandle,
    ImportSelectionQuery,
};
use bae_gpui_bae_kit_store::{
    await_answer, Delivery, LatestFeed, LatestStream, ScreenSubscription, SubscriptionEnd,
    UnansweredCount,
};
use gpui::{App, Context, Entity, Modifiers, Task};

use crate::{app_error_alert::ShowWordedError, commit_fields::FieldNotStored};

/// How a press or a plain arrow key on a row changes the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionGesture {
    /// Select the row alone.
    Replace,
    /// Add the row or take it out, leaving the others.
    Set { selected: bool },
    /// Select the range from the row picked last without Shift to the row.
    Extend,
}

impl SelectionGesture {
    /// What a press with `modifiers` asks of a row drawn as selected or not.
    pub fn from_press(modifiers: Modifiers, drawn_selected: bool) -> Self {
        if modifiers.control {
            Self::Set { selected: !drawn_selected }
        } else if modifiers.shift {
            Self::Extend
        } else {
            Self::Replace
        }
    }
}

/// The releases the person picked, which the arrow keys and Shift gestures start from.
#[derive(Clone)]
struct Picked {
    /// The release picked last, which the arrow keys move from.
    cursor: Vec<u8>,
    /// Where the next Shift gesture starts. None once a change of view takes that release out
    /// of the selection.
    shift: Option<ShiftRange>,
}

impl Picked {
    fn at(release: Vec<u8>) -> Self {
        Self { cursor: release.clone(), shift: Some(ShiftRange::at(release)) }
    }
}

#[derive(Clone)]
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

/// A read of keys that has no answer yet.
struct KeysRead {
    selects: KeysSelected,
    _task: Task<()>,
}

/// The keys a read of them selects.
enum KeysSelected {
    /// The range a Shift-click selects.
    Range,
    /// Each key, as Select All does.
    All,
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

/// The keys the person keeps selected, including rows that move out of the list.
pub struct ImportSelection {
    list: Rc<ImportListHandle>,
    count: UnansweredCount,
    report: ImportErrorReporter,
    strings: Entity<Strings>,
    /// Shows an error that the selection words itself.
    alert: ShowWordedError,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    report_bug: Box<dyn Fn(AppBug)>,
    /// None until the import list shows and after it suspends.
    open: Option<OpenSelection>,
    keys: BTreeSet<Vec<u8>>,
    /// None after Select All and after several releases are selected at once.
    picked: Option<Picked>,
    /// The read of the keys that Select All or a Shift-click selects, until it answers.
    keys_read: Option<KeysRead>,
    command: Option<Command>,
}

/// The summary's read runs while the selection is open: suspending the selection stops it.
const OPEN: &str = "the summary is read only while the selection is open";

/// What the selection has of the import list while the list is open.
#[derive(Default)]
struct OpenSelection {
    /// The list the rows show; none before the first answers.
    request: Option<BridgeImportListRequest>,
    /// What core answers about the selected rows; none before its first answer.
    summary: Option<BridgeSelectionSummary>,
    /// The live read of the summary, until it ends.
    query: Option<ImportSelectionQuery>,
    read: ScreenSubscription,
}

impl ImportSelection {
    pub fn new(
        list: Rc<ImportListHandle>,
        count: UnansweredCount,
        report: ImportErrorReporter,
        strings: Entity<Strings>,
        alert: ShowWordedError,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        report_bug: impl Fn(AppBug) + 'static,
    ) -> Self {
        Self {
            list,
            count,
            report,
            strings,
            alert,
            on_cancel_error: Rc::new(on_cancel_error),
            report_bug: Box::new(report_bug),
            open: None,
            keys: BTreeSet::new(),
            picked: None,
            keys_read: None,
            command: None,
        }
    }

    pub fn keys(&self) -> &BTreeSet<Vec<u8>> {
        &self.keys
    }

    /// The release the person picked last.
    pub fn picked_release(&self) -> Option<&[u8]> {
        Some(self.picked.as_ref()?.cursor.as_slice())
    }

    /// The releases an arrow key moves from: the one picked last, or each selected one when the
    /// person picked none.
    pub fn keys_to_move_from(&self) -> ImportKeys {
        match &self.picked {
            Some(picked) => vec![picked.cursor.clone()],
            None => self.byte_ordered_keys(),
        }
    }

    /// The release a Shift gesture's range starts from. None when the person picked none, and
    /// once a change of view takes it out of the selection.
    pub(crate) fn anchor(&self) -> Option<&[u8]> {
        Some(self.picked.as_ref()?.shift.as_ref()?.anchor.as_slice())
    }

    pub fn summary(&self) -> Option<&BridgeSelectionSummary> {
        self.open.as_ref()?.summary.as_ref()
    }

    pub fn running(&self) -> Option<&RunningSelectionAction> {
        self.command.as_ref()?.action.as_ref()
    }

    pub fn is_running(&self) -> bool {
        self.command.is_some()
    }

    pub fn open(&mut self, cx: &mut Context<Self>) -> Result<(), BridgeError> {
        let keys = self.byte_ordered_keys();
        let open = self.open.get_or_insert_default();
        if open.read.is_running() {
            return Ok(());
        }
        let query = (self.list.selection)();
        (query.set_selected)(keys)?;
        let on_cancel_error = self.on_cancel_error.clone();
        open.read.start_with_context(
            query.values.clone(),
            &self.count,
            cx,
            |selection, answer, cx| match answer {
                Ok(summary) => {
                    let open = selection.open.as_mut().expect(OPEN);
                    if open.summary.as_ref() == Some(&summary) {
                        Delivery::Unchanged
                    } else {
                        open.summary = Some(summary);
                        Delivery::Changed
                    }
                }
                Err(error) => {
                    (selection.report)(error, cx);
                    Delivery::Unchanged
                }
            },
            |selection| selection.open.as_mut().expect(OPEN).query = None,
            move |error| on_cancel_error(error),
        );
        open.query = Some(query);
        Ok(())
    }

    pub fn show_request(&mut self, request: BridgeImportListRequest) {
        let open = self.open.get_or_insert_default();
        if open.request.as_ref() != Some(&request) {
            self.keys_read = None;
            open.request = Some(request);
        }
    }

    pub fn suspend(&mut self, cx: &mut Context<Self>) -> SubscriptionEnd {
        self.keys_read = None;
        self.cancel_action(cx);
        // A selection that no list opened has no read to stop.
        let mut open = self.open.take().unwrap_or_default();
        cx.notify();
        open.read.stop()
    }

    /// Selects `keys` alone, and answers whether the selection took them: core can refuse them,
    /// which the selection reports.
    pub fn select_only(&mut self, keys: BTreeSet<Vec<u8>>, cx: &mut Context<Self>) -> bool {
        self.keys_read = None;
        let picked = match keys.first() {
            Some(key) if keys.len() == 1 => Some(Picked::at(key.clone())),
            Some(_) | None => None,
        };
        self.replace(keys, picked, cx)
    }

    /// Change the selection as `gesture` on the release at `key` does.
    pub fn pick(&mut self, key: Vec<u8>, gesture: SelectionGesture, cx: &mut Context<Self>) {
        match gesture {
            SelectionGesture::Replace => {
                self.select_only([key].into(), cx);
            }
            SelectionGesture::Set { selected } => {
                self.keys_read = None;
                let mut keys = self.keys.clone();
                if selected {
                    keys.insert(key.clone());
                } else {
                    keys.remove(&key);
                }
                self.replace(keys, Some(Picked::at(key)), cx);
            }
            SelectionGesture::Extend => self.extend(key, cx),
        }
    }

    /// Select the releases core lists from the anchor to `key`, in place of those the range
    /// selected before. With no anchor, the range starts at `key`. The arrow keys move from
    /// `key` at once. While a range is on its way, the read of the range to `key` follows it.
    fn extend(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
        let request = match self.request() {
            Ok(request) => request,
            Err(error) => {
                (self.report)(error, cx);
                return;
            }
        };
        let anchor = self.reach(key.clone());
        if !matches!(self.keys_read, Some(KeysRead { selects: KeysSelected::Range, .. })) {
            self.read_range(request, anchor, key, cx);
        }
    }

    /// Move the release picked last to `key` for a Shift gesture, and answer the anchor its
    /// range starts from: `key` itself when there is none.
    fn reach(&mut self, key: Vec<u8>) -> Vec<u8> {
        let mut picked = self.picked.take().unwrap_or_else(|| Picked::at(key.clone()));
        picked.cursor = key.clone();
        let anchor = picked.shift.get_or_insert_with(|| ShiftRange::at(key)).anchor.clone();
        self.picked = Some(picked);
        anchor
    }

    /// Take what a Shift press of an arrow key read: move to the release at `key`, and select
    /// `range`, the releases from the anchor to it, in place of those the Shift gesture before
    /// it selected.
    pub fn take_extension(&mut self, key: Vec<u8>, range: ImportKeys, cx: &mut Context<Self>) {
        // A Shift-click's range still on its way is older than this one, and Select All's keys
        // would replace it.
        self.keys_read = None;
        self.reach(key);
        self.take_range(range, cx);
    }

    /// Select the range from `anchor` to `end` once core lists it, then read the range to the
    /// release picked last, when a Shift-click moved there meanwhile.
    fn read_range(
        &mut self,
        request: BridgeImportListRequest,
        anchor: Vec<u8>,
        end: Vec<u8>,
        cx: &mut Context<Self>,
    ) {
        let answer = (self.list.keys_between)(request.clone(), anchor, end.clone());
        self.read_keys(KeysSelected::Range, answer, cx, move |selection, range, cx| {
            if let Some(range) = range {
                selection.take_range(range, cx);
            }
            let Some(Picked { cursor, shift: Some(shift) }) = &selection.picked else {
                const DETAIL: &str = "A Shift range was read with no Shift gesture picked";
                (selection.report_bug)(DETAIL.into());
                (selection.report)(BridgeError::internal(DETAIL), cx);
                return;
            };
            if *cursor != end {
                let (anchor, cursor) = (shift.anchor.clone(), cursor.clone());
                selection.read_range(request, anchor, cursor, cx);
            }
        });
    }

    /// Select `range` in place of the releases the Shift gesture before it selected.
    fn take_range(&mut self, range: ImportKeys, cx: &mut Context<Self>) {
        let mut keys = self.keys.clone();
        let mut picked = self.picked.clone();
        if let Some(shift) = picked.as_mut().and_then(|picked| picked.shift.as_mut()) {
            for key in &shift.selected {
                keys.remove(key);
            }
            shift.selected = range.clone();
        }
        keys.extend(range);
        self.replace(keys, picked, cx);
    }

    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        match self.request() {
            Ok(request) => {
                let answer = (self.list.keys)(request);
                self.read_keys(KeysSelected::All, answer, cx, |selection, keys, cx| {
                    if let Some(keys) = keys {
                        selection.replace(keys.into_iter().collect(), None, cx);
                    }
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
        self.keys_read = None;
        let mut keys = self.keys.clone();
        for key in removed {
            keys.remove(key);
        }
        // The arrow keys stay on the release picked last: core finds whether the list shows it.
        let mut picked = self.picked.clone();
        if let Some(picked) = &mut picked {
            picked.shift = picked.shift.take().filter(|shift| !removed.contains(&shift.anchor));
        }
        self.replace(keys, picked, cx);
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
        let keys = self.byte_ordered_keys();
        let take = move |selection: &mut Self, release: Option<Vec<u8>>, cx: &mut Context<Self>| {
            if let Some(release) = release {
                selection.select_only([release.clone()].into(), cx);
                combined(release, cx);
            }
        };
        self.start(None, keys, before, take, cx, |list, request, keys| {
            (list.combine_selection)(request, keys)
        });
    }

    /// Reads the release at `key`, which a pane shows, as the releases it is made of once
    /// `before` stores the field, and selects them. It does nothing once the release has left the
    /// selection, which can happen before the pane turns its button off.
    pub fn separate(
        &mut self,
        key: Vec<u8>,
        before: Task<Result<(), FieldNotStored>>,
        cx: &mut Context<Self>,
    ) {
        if !self.keys.contains(&key) {
            tracing::debug!("The release to keep as separate releases is no longer selected");
            return;
        }
        let take = |selection: &mut Self, releases: Option<ImportKeys>, cx: &mut Context<Self>| {
            if let Some(releases) = releases {
                selection.select_only(releases.into_iter().collect(), cx);
            }
        };
        self.start(None, vec![key], before, take, cx, |list, request, keys| {
            (list.separate_selection)(request, keys)
        });
    }

    /// Runs `action` over the selected rows that offer it once `before` stores the field.
    pub fn run(
        &mut self,
        action: BridgeCandidateAction,
        before: Task<Result<(), FieldNotStored>>,
        cx: &mut Context<Self>,
    ) {
        self.run_then(action, before, |_| {}, cx);
    }

    /// Does what [`Self::run`] does, and answers the keys of the rows core did not change once
    /// the action ends: those it failed on, each selected one when it did not run the action,
    /// and none when the person cancelled it.
    pub fn run_answering(
        &mut self,
        action: BridgeCandidateAction,
        before: Task<Result<(), FieldNotStored>>,
        cx: &mut Context<Self>,
    ) -> Task<Vec<Vec<u8>>> {
        let (answer, answered) = async_channel::bounded(1);
        let chosen = self.byte_ordered_keys();
        let then = move |failures: Option<Vec<BridgeSelectionActionFailure>>| {
            let failed = match failures {
                None => chosen,
                Some(failures) => {
                    failures.into_iter().map(|failure| failure.candidate_key).collect()
                }
            };
            if answer.try_send(failed).is_err() {
                tracing::debug!("Nothing waits for the action's answer");
            }
        };
        self.run_then(action, before, then, cx);
        cx.spawn(async move |_, _| match answered.recv().await {
            Ok(failed) => failed,
            // A cancelled action drops the sender with no answer sent, which closes the channel.
            Err(async_channel::RecvError) => {
                tracing::debug!("The action was cancelled, so it counts for no row");
                Vec::new()
            }
        })
    }

    fn run_then(
        &mut self,
        action: BridgeCandidateAction,
        before: Task<Result<(), FieldNotStored>>,
        then: impl FnOnce(Option<Vec<BridgeSelectionActionFailure>>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let keys = self.byte_ordered_keys();
        let take = move |selection: &mut Self,
                         failures: Option<Vec<BridgeSelectionActionFailure>>,
                         cx: &mut Context<Self>| {
            if let Some(failures) = &failures {
                selection.show_failures(action, failures, cx);
            }
            then(failures);
        };
        self.start(Some(action), keys, before, take, cx, move |list, request, keys| {
            (list.run_selection_action)(request, action, keys)
        });
    }

    pub fn cancel_action(&mut self, cx: &mut Context<Self>) {
        if self.command.take().is_some() {
            cx.notify();
        }
    }

    /// Hand `take` the keys `answer` reads, or none when core fails, which the selection
    /// reports. The read takes the place of any read of keys on its way.
    fn read_keys(
        &mut self,
        selects: KeysSelected,
        answer: ImportAnswer<ImportKeys>,
        cx: &mut Context<Self>,
        take: impl FnOnce(&mut Self, Option<ImportKeys>, &mut Context<Self>) + 'static,
    ) {
        let task = answer_command(&self.count, answer, cx, move |selection, answer, cx| {
            selection.keys_read = None;
            let keys = match answer {
                CommandAnswer::Returned(keys) => Some(keys),
                CommandAnswer::Failed(error) => {
                    (selection.report)(error, cx);
                    None
                }
            };
            take(selection, keys, cx);
        });
        self.keys_read = Some(KeysRead { selects, _task: task });
    }

    fn replace(
        &mut self,
        keys: BTreeSet<Vec<u8>>,
        picked: Option<Picked>,
        cx: &mut Context<Self>,
    ) -> bool {
        if keys == self.keys {
            self.picked = picked;
            return true;
        }
        if let Some(OpenSelection { query: Some(query), read, .. }) = &mut self.open {
            if let Err(error) = (query.set_selected)(keys.iter().cloned().collect()) {
                (self.report)(error, cx);
                return false;
            }
            read.expect_answer(&self.count);
        }
        self.keys = keys;
        self.picked = picked;
        cx.notify();
        true
    }

    fn request(&self) -> Result<BridgeImportListRequest, BridgeError> {
        let request = self.open.as_ref().and_then(|open| open.request.clone());
        request.ok_or_else(|| BridgeError::internal("The import list is not open"))
    }

    fn byte_ordered_keys(&self) -> ImportKeys {
        self.keys.iter().cloned().collect()
    }

    /// Shows one error that names each row `action` failed on, with why. A failure with no
    /// words for a person, as a cancellation has none, adds no line.
    fn show_failures(
        &self,
        action: BridgeCandidateAction,
        failures: &[BridgeSelectionActionFailure],
        cx: &mut App,
    ) {
        let strings = self.strings.read(cx);
        let reported: Vec<DisplayError> = failures
            .iter()
            .filter_map(|failure| {
                tracing::error!(
                    ?action,
                    key = %bridge_candidate_key_text(failure.candidate_key.clone()),
                    error = ?failure.error,
                    "An action over the import list failed on a row"
                );
                let error = failure.error.display_error(strings)?;
                Some(error.adding_context(&failure.name, strings))
            })
            .collect();
        if let Some(joined) = DisplayError::joined(&reported) {
            (self.alert)(joined, cx);
        }
    }

    /// Asks core for what `run` answers once `before` stores the field. `take` gets what core
    /// answered, or `None` when core did not do it: another command runs, the list is not open,
    /// `before` refused it or the call failed. It does not run for a cancelled command.
    fn start<T: 'static>(
        &mut self,
        action: Option<BridgeCandidateAction>,
        keys: ImportKeys,
        before: Task<Result<(), FieldNotStored>>,
        take: impl FnOnce(&mut Self, Option<T>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
        run: impl FnOnce(&ImportListHandle, BridgeImportListRequest, ImportKeys) -> ImportAnswer<T>,
    ) {
        if self.command.is_some() {
            take(self, None, cx);
            return;
        }
        let request = match self.request() {
            Ok(request) => request,
            Err(error) => {
                (self.report)(error, cx);
                take(self, None, cx);
                return;
            }
        };
        let action = action.map(|action| {
            let (progress, feed) = (self.list.selection_action_progress)(self.report.clone(), cx);
            RunningSelectionAction { action, progress, _feed: feed }
        });
        let command = run(&self.list, request, keys);
        let task = answer_command(
            &self.count,
            async move {
                Ok(match await_answer(before).await {
                    Ok(()) => Some(command.await),
                    Err(FieldNotStored) => None,
                })
            },
            cx,
            move |selection, answer, cx| {
                selection.command = None;
                match answer {
                    CommandAnswer::Returned(Some(Ok(result))) => take(selection, Some(result), cx),
                    CommandAnswer::Returned(None) => take(selection, None, cx),
                    CommandAnswer::Returned(Some(Err(
                        BridgeError::Cancelled | BridgeError::ShuttingDown,
                    ))) => {}
                    CommandAnswer::Returned(Some(Err(error))) | CommandAnswer::Failed(error) => {
                        (selection.report)(error, cx);
                        take(selection, None, cx);
                    }
                }
                cx.notify();
            },
        );
        self.command = Some(Command { action, _task: task });
        cx.notify();
    }
}
