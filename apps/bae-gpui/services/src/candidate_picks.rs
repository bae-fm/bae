use std::{collections::HashMap, future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    BridgeCatalogApplyStep, BridgeError, BridgeErrorCategory, BridgeLookupRef, BridgePaneOutcome,
    BridgePressingLink,
};
use bae_gpui_bae_kit_services::{ImportAnswer, ImportErrorReporter};
use bae_gpui_bae_kit_store::{Delivery, ScreenSubscription, UnansweredCount};
use gpui::{App, Context, Entity, EventEmitter, Subscription, Task};

use crate::{
    candidate_pane_state::PaneMove,
    commit_fields::{FieldNotStored, Stored},
    desktop_subscriptions::{move_pane_of, CandidateHeadArrived, ImportSelectionObservation},
    importer::Importer,
    serial_commands::run_to_its_end,
};

/// Why the pressing the person picked could not be applied, which its row shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseSelectionFailure {
    /// The release the picked row shows first, which names that row.
    pub release: BridgeLookupRef,
    pub error: DisplayError,
}

/// The pick a row waits on: the release the row shows first, and the step core's read of it
/// is at.
#[derive(Debug, PartialEq, Eq)]
pub struct LoadingPick<'a> {
    pub release: &'a BridgeLookupRef,
    pub step: Option<&'a BridgeCatalogApplyStep>,
}

/// How a candidate's pick ended, for the pane.
#[derive(Debug)]
pub enum PickEnded {
    /// The pick wrote the draft it read.
    Applied { key: Vec<u8> },
    /// Core refused the picked release, which its row says too.
    Refused { key: Vec<u8>, error: DisplayError },
}

enum PickState {
    Applying {
        /// The picked row's release; none for a command that names no row.
        release: Option<BridgeLookupRef>,
        step: Option<BridgeCatalogApplyStep>,
        /// Waits for what comes ahead of the pick, asks core and ends the pick with its answer.
        /// Dropping it before it asks keeps the pick from core.
        _command: Task<()>,
        _steps: ScreenSubscription,
        /// Tells whoever waits how the pick ended. The call to core keeps a sender too, so the
        /// wait for a pick that another replaces lasts until core answers it, unless a cancel
        /// closes the channel.
        ended: async_channel::Sender<Stored>,
        /// The `ended` of each pick this one took the place of, for a cancel to close. Weak, so
        /// that each of those channels still closes once core has answered.
        replaced: Vec<async_channel::WeakSender<Stored>>,
    },
    Failed(ReleaseSelectionFailure),
}

/// A command on a candidate's draft, and what comes ahead of it.
struct DraftCommand {
    /// Answers whether core stored what comes ahead of the command.
    before: Task<Stored>,
    /// Asks core when first awaited.
    call: ImportAnswer<BridgePaneOutcome>,
}

struct Pick {
    /// The identity of the audio the folder held when the person picked.
    audio: String,
    state: PickState,
}

/// What each candidate's metadata pick is doing, under the candidate's key. A pick is a choice
/// about one folder, so looking at another candidate neither cancels its read nor loses its
/// failure. It ends when its command does, and is cancelled when the folder is gone or holds
/// other audio.
pub struct CandidatePicks<I: Importer> {
    importer: Arc<I>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
    report: ImportErrorReporter,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    picks: HashMap<Vec<u8>, Pick>,
}

impl<I: Importer> EventEmitter<PickEnded> for CandidatePicks<I> {}

impl<I: Importer> CandidatePicks<I> {
    pub fn new(
        importer: Arc<I>,
        strings: Entity<Strings>,
        unanswered: UnansweredCount,
        report: ImportErrorReporter,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            importer,
            strings,
            unanswered,
            report,
            on_cancel_error: Rc::new(on_cancel_error),
            picks: HashMap::new(),
        }
    }

    /// Link the candidate at `key` to the release `link` names and read its draft from it, once
    /// `before` stores what the read replaces. The candidate counts as applying from now on.
    /// A newer pick takes the place of an older one.
    ///
    /// This and the other picks answer how the pick ended: refused when `before` is refused or
    /// core refuses the pick, and stored when core stored it, a newer pick replaced it or it was
    /// cancelled, since core refused nothing then. A replaced pick that core was asked for
    /// answers once core has, or once the pick that took its place is cancelled.
    pub fn pick(
        &mut self,
        key: Vec<u8>,
        audio: String,
        link: BridgePressingLink,
        before: Task<Stored>,
        cx: &mut Context<Self>,
    ) -> Task<Stored> {
        let apply = self.importer.catalog_apply();
        let release = link.record.clone();
        let importer = self.importer.clone();
        let asked = key.clone();
        let sink = apply.apply;
        let call =
            Box::pin(
                async move { importer.apply_candidate_external_metadata(asked, link, sink).await },
            );
        let mut steps = ScreenSubscription::default();
        let on_cancel_error = self.on_cancel_error.clone();
        let step_key = key.clone();
        steps.start_with_context(
            apply.steps,
            &self.unanswered,
            cx,
            move |picks: &mut Self, answer, cx| picks.receive_step(&step_key, answer, cx),
            |_| {},
            move |error| on_cancel_error(error),
        );
        self.apply(key, audio, Some(release), steps, DraftCommand { before, call }, cx)
    }

    /// Read the candidate's files' own tags into its draft, once `before` stores what the read
    /// replaces. The candidate counts as applying from now on.
    pub fn read_file_tags(
        &mut self,
        key: Vec<u8>,
        audio: String,
        before: Task<Stored>,
        cx: &mut Context<Self>,
    ) -> Task<Stored> {
        let read = |importer: Arc<I>, key| importer.apply_candidate_file_metadata(key);
        self.answer(key, audio, before, read, cx)
    }

    /// Keep the candidate's own draft over what its lookup offered, once `before` stores what
    /// comes ahead of it.
    pub fn keep_own_draft(
        &mut self,
        key: Vec<u8>,
        audio: String,
        before: Task<Stored>,
        cx: &mut Context<Self>,
    ) -> Task<Stored> {
        let keep = |importer: Arc<I>, key| importer.keep_candidate_draft(key);
        self.answer(key, audio, before, keep, cx)
    }

    /// Link the candidate to the album the offered pressings are of, its pressing unknown, once
    /// `before` stores what comes ahead of it.
    pub fn link_shared_album(
        &mut self,
        key: Vec<u8>,
        audio: String,
        before: Task<Stored>,
        cx: &mut Context<Self>,
    ) -> Task<Stored> {
        let link = |importer: Arc<I>, key| importer.link_candidate_shared_album(key);
        self.answer(key, audio, before, link, cx)
    }

    /// Run a `command` that answers the candidate's draft and names no row, once `before` stores
    /// what comes ahead of it.
    fn answer<C>(
        &mut self,
        key: Vec<u8>,
        audio: String,
        before: Task<Stored>,
        command: impl FnOnce(Arc<I>, Vec<u8>) -> C + 'static,
        cx: &mut Context<Self>,
    ) -> Task<Stored>
    where
        C: Future<Output = Result<BridgePaneOutcome, BridgeError>> + 'static,
    {
        let importer = self.importer.clone();
        let asked = key.clone();
        let call = Box::pin(async move { command(importer, asked).await });
        let steps = ScreenSubscription::default();
        self.apply(key, audio, None, steps, DraftCommand { before, call }, cx)
    }

    /// Whether a command that writes the candidate's draft is running.
    pub fn is_applying(&self, key: &[u8]) -> bool {
        matches!(self.picks.get(key), Some(Pick { state: PickState::Applying { .. }, .. }))
    }

    pub fn loading_pick(&self, key: &[u8]) -> Option<LoadingPick<'_>> {
        match &self.picks.get(key)?.state {
            PickState::Applying { release: Some(release), step, .. } => {
                Some(LoadingPick { release, step: step.as_ref() })
            }
            PickState::Applying { release: None, .. } | PickState::Failed(_) => None,
        }
    }

    pub fn failure(&self, key: &[u8]) -> Option<&ReleaseSelectionFailure> {
        match &self.picks.get(key)?.state {
            PickState::Failed(failure) => Some(failure),
            PickState::Applying { .. } => None,
        }
    }

    /// Cancel the candidate's pick when its folder now holds other audio than the person
    /// picked for.
    pub(crate) fn check_audio(&mut self, key: &[u8], audio: &str, cx: &mut Context<Self>) {
        if self.picks.get(key).is_some_and(|pick| pick.audio != audio) {
            self.cancel(key, cx);
        }
    }

    /// Drop the candidate's pick, which ends at once the waits for it and for each pick it took
    /// the place of, with nothing refused. Core's answers to them change nothing: core stores a
    /// pick under the files it read, so a pick for other audio cannot move what a later command
    /// reads, and no command has to go after it.
    pub(crate) fn cancel(&mut self, key: &[u8], cx: &mut Context<Self>) {
        let Some(pick) = self.picks.remove(key) else { return };
        if let PickState::Applying { ended, replaced, .. } = pick.state {
            tell(&ended, Ok(()));
            let replaced = replaced.iter().filter_map(async_channel::WeakSender::upgrade);
            for wait in replaced.chain([ended]) {
                wait.close();
            }
        }
        cx.notify();
    }

    /// Keep the pick under `key` until core answers `command`, which asks core once what comes
    /// ahead of it is stored. Replacing or removing the pick drops its step read and keeps a
    /// command that core has not been asked for from core. core finishes a command it has
    /// begun, so one that core was asked for goes on, and its answer changes nothing. Answers
    /// how the pick ended.
    fn apply(
        &mut self,
        key: Vec<u8>,
        audio: String,
        release: Option<BridgeLookupRef>,
        steps: ScreenSubscription,
        DraftCommand { before, call }: DraftCommand,
        cx: &mut Context<Self>,
    ) -> Task<Stored> {
        let settled = key.clone();
        let (ended, end) = async_channel::bounded(1);
        let asking = ended.clone();
        let command = cx.spawn(async move |picks, cx| {
            let answer = match before.await {
                Ok(()) => {
                    // The call has a task of its own that nothing cancels, so that what comes
                    // after the pick waits until core has ended it.
                    cx.update(|cx| {
                        let call = cx.spawn(async move |_| {
                            let _waited_for = asking;
                            // Logged here, where the answer to a replaced pick arrives too.
                            call.await.inspect_err(|error| {
                                tracing::warn!("Core failed a metadata pick: {error}");
                            })
                        });
                        run_to_its_end(call, cx)
                    })
                    .await
                }
                Err(refused) => Err(refused.into()),
            };
            let settle = picks.update(cx, |picks, cx| picks.settle(&settled, answer, cx));
            if settle.is_err() {
                tracing::debug!("The library closed before a metadata pick ended");
            }
        });
        let replaced = match self.picks.remove(&key) {
            Some(Pick {
                state: PickState::Applying { ended: older, mut replaced, .. }, ..
            }) => {
                // The newer pick takes its place, so nothing refused it.
                tell(&older, Ok(()));
                replaced.push(older.downgrade());
                replaced
            }
            Some(Pick { state: PickState::Failed(_), .. }) | None => Vec::new(),
        };
        let state = PickState::Applying {
            release,
            step: None,
            _command: command,
            _steps: steps,
            ended,
            replaced,
        };
        self.picks.insert(key, Pick { audio, state });
        cx.notify();
        heard(end, cx)
    }

    fn receive_step(
        &mut self,
        key: &[u8],
        answer: Result<Option<BridgeCatalogApplyStep>, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        let Some(Pick { state: PickState::Applying { step, .. }, .. }) = self.picks.get_mut(key)
        else {
            unreachable!("a step read ends with its pick")
        };
        match answer {
            Ok(answer) if *step != answer => {
                *step = answer;
                Delivery::Changed
            }
            Ok(_) => Delivery::Unchanged,
            Err(error) => {
                if !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
                    (self.report)(error, cx);
                }
                Delivery::Unchanged
            }
        }
    }

    /// End the pick as its command came out. A pane command's failure is stated on the pane
    /// from what core stored; a catalog release that failed to load, or that core refused for
    /// its track count, says so on its own row; any other failure is told to the person.
    fn settle(
        &mut self,
        key: &[u8],
        answer: Result<BridgePaneOutcome, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        let Some(pick) = self.picks.get_mut(key) else {
            unreachable!("a pick's command ends with its pick")
        };
        let PickState::Applying { release, ended, .. } = &pick.state else {
            unreachable!("only a command that runs can end")
        };
        let release = release.clone();
        let stored = match answer {
            Ok(BridgePaneOutcome::Done) => Ok(()),
            Ok(BridgePaneOutcome::Failed) | Err(_) => Err(FieldNotStored),
        };
        tell(ended, stored);
        match answer {
            Ok(BridgePaneOutcome::Done) => {
                self.picks.remove(key);
                cx.emit(PickEnded::Applied { key: key.to_vec() });
            }
            Ok(BridgePaneOutcome::Failed)
            | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {
                self.picks.remove(key);
            }
            Err(error) => match release {
                Some(release) => match row_error(&error, self.strings.read(cx)) {
                    Some(error) => {
                        cx.emit(PickEnded::Refused { key: key.to_vec(), error: error.clone() });
                        pick.state = PickState::Failed(ReleaseSelectionFailure { release, error });
                    }
                    None => {
                        self.picks.remove(key);
                    }
                },
                None => {
                    self.picks.remove(key);
                    (self.report)(error, cx);
                }
            },
        }
        cx.notify();
    }
}

/// Waits until a pick has ended, and answers how. A refusal answers at once; a pick that is
/// stored or replaced answers once core has answered what it was asked for it, and a cancel
/// closes the channel, which ends the wait at once.
fn heard<T: 'static>(end: async_channel::Receiver<Stored>, cx: &mut Context<T>) -> Task<Stored> {
    cx.spawn(async move |_, _| {
        let mut stored = Err(FieldNotStored);
        // The channel closes once the pick and its call to core have dropped their senders, or
        // when a cancel closes it, after what was told.
        while let Ok(told) = end.recv().await {
            stored = told;
            if stored.is_err() {
                break;
            }
        }
        stored
    })
}

/// Tells whoever waits for a pick how it ended.
fn tell(ended: &async_channel::Sender<Stored>, stored: Stored) {
    if ended.try_send(stored).is_err() {
        tracing::debug!("Nothing waits for the metadata pick to end");
    }
}

/// A failed pick as its row says it. The detail under the line is the one core says to show.
fn row_error(error: &BridgeError, strings: &Strings) -> Option<DisplayError> {
    let displayed = error.display_error(strings)?;
    if matches!(
        error,
        BridgeError::Diagnostic { category: BridgeErrorCategory::MetadataTrackCount { .. }, .. }
    ) {
        return Some(displayed);
    }
    Some(displayed.rewording(|line| {
        bae_gpui_bae_kit::text!(strings, Localizable, "Failed to load release details: %@", line)
            .into_owned()
    }))
}

/// End the picks the candidate pane's reads say are over, move the pane back to the draft when
/// the pick of the candidate it shows lands, and tell the person through `off_list` why core
/// refused a picked release once the pane no longer lists it on Find online.
pub fn follow_picks<I: Importer>(
    picks: &Entity<CandidatePicks<I>>,
    pane: &Entity<ImportSelectionObservation>,
    off_list: impl Fn(DisplayError, &mut App) + 'static,
    cx: &mut App,
) -> [Subscription; 2] {
    let heard = picks.clone();
    let heads = cx.subscribe(pane, move |_, head: &CandidateHeadArrived, cx| {
        heard.update(cx, |picks, cx| match &head.audio {
            Some(audio) => picks.check_audio(&head.key, audio, cx),
            None => picks.cancel(&head.key, cx),
        });
    });
    let pane = pane.downgrade();
    let ended = cx.subscribe(picks, move |_, ended: &PickEnded, cx| {
        let Some(pane) = pane.upgrade() else {
            tracing::debug!("The pane closed before it heard how a pick ended: {ended:?}");
            return;
        };
        match ended {
            PickEnded::Applied { key } => move_pane_of(&pane, key, PaneMove::Draft, cx),
            PickEnded::Refused { key, error } => {
                if !pane.read(cx).searching(key, cx) {
                    off_list(error.clone(), cx);
                }
            }
        }
    });
    [heads, ended]
}
