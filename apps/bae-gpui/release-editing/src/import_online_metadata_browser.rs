//! Find online for a folder, over the reads of the candidate the window has selected.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCandidateStage, BridgeConfig, BridgeError, BridgeImportCandidateHead, BridgePressingLink,
};
use bae_gpui_bae_kit_services::{send_command, CandidateIdentifyReads, CommandAnswer, ImageCore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, PaneMove},
    candidate_picks::CandidatePicks,
    commit_fields::{CommitFields, FieldNotStored},
    desktop_subscriptions::{move_pane_of, ImportSelectionObservation},
    importer::Importer,
};
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, EntityId, IntoElement, ParentElement, Render,
    Styled, Subscription, Task, Window,
};

use crate::{
    pressing_actions::OpenLink, CandidateActions, CandidateRuntimeReader, FindOnlineHost,
    FindOnlineWindow, GpuiFindOnlineContainer, IdentifySubject, SearchCall, ShownFindOnline,
    ShownPick,
};

/// Tells the person of a command core refused.
type ReportError = Rc<dyn Fn(BridgeError, &mut App)>;

/// What the browser draws with and calls.
pub struct FindOnlineBrowserParts<I: Importer, H: ImageCore> {
    importer: Arc<I>,
    unanswered: UnansweredCount,
    reads: Rc<dyn CandidateIdentifyReads>,
    /// The folder the window has selected.
    selection: Entity<ImportSelectionObservation>,
    picks: Entity<CandidatePicks<I>>,
    /// Stores the field with the focus, before a command replaces what it edits.
    commit: CommitFields,
    config: Entity<BridgeConfig>,
    window: FindOnlineWindow<H>,
    open_settings: WindowAction,
    open_link: OpenLink,
    on_error: ReportError,
    /// Hears a read whose cancel core refused.
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

impl<I: Importer, H: ImageCore> Clone for FindOnlineBrowserParts<I, H> {
    fn clone(&self) -> Self {
        Self {
            importer: self.importer.clone(),
            unanswered: self.unanswered.clone(),
            reads: self.reads.clone(),
            selection: self.selection.clone(),
            picks: self.picks.clone(),
            commit: self.commit.clone(),
            config: self.config.clone(),
            window: self.window.clone(),
            open_settings: self.open_settings.clone(),
            open_link: self.open_link.clone(),
            on_error: self.on_error.clone(),
            on_cancel_error: self.on_cancel_error.clone(),
        }
    }
}

impl<I: Importer, H: ImageCore> FindOnlineBrowserParts<I, H> {
    pub fn new(
        importer: Arc<I>,
        unanswered: UnansweredCount,
        reads: Rc<dyn CandidateIdentifyReads>,
        selection: Entity<ImportSelectionObservation>,
        picks: Entity<CandidatePicks<I>>,
        commit: CommitFields,
        config: Entity<BridgeConfig>,
        window: FindOnlineWindow<H>,
        open_settings: WindowAction,
        open_link: OpenLink,
        on_error: ReportError,
        on_cancel_error: Rc<dyn Fn(BridgeError)>,
    ) -> Self {
        Self {
            importer,
            unanswered,
            reads,
            selection,
            picks,
            commit,
            config,
            window,
            open_settings,
            open_link,
            on_error,
            on_cancel_error,
        }
    }
}

/// A candidate as the pane draws it, which the pane of a candidate the person has left keeps.
#[derive(Clone)]
struct BrowserCandidate {
    head: Entity<Option<BridgeImportCandidateHead>>,
    state: Entity<CandidatePaneState>,
}

struct DrawnPane<H: ImageCore> {
    /// The pane state the pane draws, which the selection replaces.
    state: EntityId,
    key: Vec<u8>,
    /// The line under a picked row, which reads the pick's step itself.
    step: AnyView,
    pick: ShownPick,
    pane: Entity<GpuiFindOnlineContainer<H>>,
}

/// One folder's Find online pane at a time, with what is in flight for it. The previous
/// folder's pane stays until the next one's reads have answered, its controls inert.
pub struct ImportOnlineMetadataBrowser<I: Importer, H: ImageCore> {
    parts: FindOnlineBrowserParts<I, H>,
    reader: CandidateRuntimeReader<BrowserCandidate>,
    drawn: Option<DrawnPane<H>>,
    /// Follows the head entity of the selected folder, which the selection replaces.
    head: Option<(EntityId, Subscription)>,
    _subscriptions: [Subscription; 3],
}

impl<I: Importer, H: ImageCore> ImportOnlineMetadataBrowser<I, H> {
    pub fn new(
        parts: FindOnlineBrowserParts<I, H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let on_cancel_error = parts.on_cancel_error.clone();
        let reader = CandidateRuntimeReader::new(
            parts.reads.clone(),
            parts.unanswered.clone(),
            move |error| on_cancel_error(error),
            cx,
        );
        let subscriptions = [
            reader.observe_in(window, cx, |browser, window, cx| browser.refresh(window, cx)),
            cx.observe_in(&parts.selection, window, |browser, _, window, cx| {
                browser.follow_selection(window, cx)
            }),
            cx.observe_in(&parts.picks, window, |browser, _, window, cx| {
                browser.follow_pick(window, cx)
            }),
        ];
        let mut browser =
            Self { parts, reader, drawn: None, head: None, _subscriptions: subscriptions };
        browser.follow_selection(window, cx);
        browser
    }

    fn follow_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let selection = self.parts.selection.read(cx);
        let shown = selection.shown(cx).zip(selection.state()).map(|(candidate, state)| {
            (
                candidate.key.clone(),
                BrowserCandidate { head: candidate.head.clone(), state: state.clone() },
            )
        });
        match &shown {
            Some((_, candidate)) => {
                let head = candidate.head.entity_id();
                if self.head.as_ref().is_none_or(|(followed, _)| *followed != head) {
                    let subscription =
                        cx.observe_in(&candidate.head, window, |browser, _, window, cx| {
                            browser.refresh(window, cx)
                        });
                    self.head = Some((head, subscription));
                }
            }
            None => self.head = None,
        }
        self.reader.show(shown, cx);
        self.refresh(window, cx);
    }

    /// Show the pane a change of its pick. A new step changes nothing the pane is given: the
    /// picked row's line reads it.
    fn follow_pick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drawn) = &self.drawn else { return };
        if self.shown_pick(&drawn.key, &drawn.step, cx) != drawn.pick {
            self.refresh(window, cx);
        }
    }

    fn shown_pick(&self, key: &[u8], step: &AnyView, cx: &App) -> ShownPick {
        let picks = self.parts.picks.read(cx);
        ShownPick {
            loading: picks.loading_pick(key).map(|loading| (loading.release.clone(), step.clone())),
            failure: picks.failure(key).cloned(),
        }
    }

    /// Show the pane what the reads and the stores now say of the candidate it draws.
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drawn) = self.reader.drawn(cx) else {
            if self.drawn.take().is_some() {
                cx.notify();
            }
            return;
        };
        let previous = self.parts.selection.read(cx).selected() != Some(drawn.key.as_slice());
        let head = drawn.candidate.head.read(cx).clone();
        let state = drawn.candidate.state.entity_id();
        let step = match &self.drawn {
            Some(pane) if pane.state == state => pane.step.clone(),
            _ => self.pick_step(drawn.key.clone(), cx),
        };
        let pick = self.shown_pick(&drawn.key, &step, cx);
        // A folder the selection no longer holds states nothing of it.
        let head = head.as_ref();
        let pane_failure = head.and_then(|head| match &head.stage {
            BridgeCandidateStage::Drafting { pane_failure, .. } => pane_failure.clone(),
            BridgeCandidateStage::Imported { .. } => None,
        });
        let shown = ShownFindOnline {
            read: drawn.shown.map(|shown| shown.read),
            pane_failure,
            needs_you: head.and_then(|head| head.live.needs_you),
            pick: pick.clone(),
            importing: head.is_some_and(|head| !head.takes_picks),
            enabled: !previous && head.is_some_and(|head| head.actionable),
            has_source: false,
            shows_discogs_bar: false,
        };
        match &mut self.drawn {
            Some(pane) if pane.state == state => {
                pane.pick = pick;
                pane.pane.update(cx, |pane, cx| pane.show(shown, window, cx));
            }
            _ => self.open(drawn.key, drawn.candidate.state, step, shown, window, cx),
        }
        cx.notify();
    }

    fn pick_step(&self, key: Vec<u8>, cx: &mut Context<Self>) -> AnyView {
        let step = move |picks: &CandidatePicks<I>| {
            picks.loading_pick(&key).and_then(|loading| loading.step.copied())
        };
        self.parts.window.pick_step(&self.parts.picks, step, cx)
    }

    /// A new candidate's pane, whose controls act on that candidate.
    fn open(
        &mut self,
        key: Vec<u8>,
        state: Entity<CandidatePaneState>,
        step: AnyView,
        shown: ShownFindOnline,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let host = self.host(&key, cx);
        let parts = self.parts.window.clone();
        let config = self.parts.config.clone();
        let drawn_state = state.entity_id();
        let pick = shown.pick.clone();
        let pane = cx
            .new(|cx| GpuiFindOnlineContainer::new(state, host, parts, config, shown, window, cx));
        self.drawn = Some(DrawnPane { state: drawn_state, key, step, pick, pane });
    }

    fn host(&self, key: &[u8], cx: &Context<Self>) -> FindOnlineHost {
        let browser = cx.entity().downgrade();
        let call = {
            let (browser, key) = (browser.clone(), key.to_vec());
            move |call: SearchCall, _: &mut Window, cx: &mut App| {
                drop(browser.update(cx, |browser, cx| browser.send(&key, call, cx)));
            }
        };
        let pick = {
            let (browser, key) = (browser.clone(), key.to_vec());
            move |link: BridgePressingLink, _: &mut Window, cx: &mut App| {
                drop(browser.update(cx, |browser, cx| browser.pick(&key, link, cx)));
            }
        };
        let answer = |answered: fn(&mut Self, &[u8], &mut Context<Self>)| -> WindowAction {
            let (browser, key) = (browser.clone(), key.to_vec());
            Rc::new(move |_, cx| {
                drop(browser.update(cx, |browser, cx| answered(browser, &key, cx)));
            })
        };
        let back = {
            let (selection, key) = (self.parts.selection.clone(), key.to_vec());
            move |_: &mut Window, cx: &mut App| move_pane_of(&selection, &key, PaneMove::Draft, cx)
        };
        FindOnlineHost {
            back: Some(Rc::new(back)),
            candidate: Some(CandidateActions {
                cancel_identification: answer(Self::cancel_identification),
                keep_own_draft: answer(Self::keep_own_draft),
                link_shared_album: answer(Self::link_shared_album),
            }),
            open_settings: self.parts.open_settings.clone(),
            call: Rc::new(call),
            pick: Rc::new(pick),
            open_link: self.parts.open_link.clone(),
        }
    }

    /// Whether `key` is the candidate the window has selected, which alone the pane's controls
    /// act on.
    fn selected(&self, key: &[u8], cx: &App) -> bool {
        self.parts.selection.read(cx).selected() == Some(key)
    }

    fn send(&mut self, key: &[u8], call: SearchCall, cx: &mut Context<Self>) {
        let on_error = self.parts.on_error.clone();
        self.reader.send(
            key,
            IdentifySubject::Folder,
            call,
            self.parts.importer.clone(),
            move |error, cx| on_error(error, cx),
            cx,
        );
    }

    fn pick(&mut self, key: &[u8], link: BridgePressingLink, cx: &mut Context<Self>) {
        let Some((audio, before)) = self.answering(key, cx) else { return };
        self.parts.picks.update(cx, |picks, cx| picks.pick(key.to_vec(), audio, link, before, cx));
    }

    /// Keep the candidate's own draft over what its lookup offered.
    fn keep_own_draft(&mut self, key: &[u8], cx: &mut Context<Self>) {
        let Some((audio, before)) = self.answering(key, cx) else { return };
        self.parts
            .picks
            .update(cx, |picks, cx| picks.keep_own_draft(key.to_vec(), audio, before, cx));
    }

    /// Link the candidate to the album the offered pressings are of, its pressing unknown.
    fn link_shared_album(&mut self, key: &[u8], cx: &mut Context<Self>) {
        let Some((audio, before)) = self.answering(key, cx) else { return };
        self.parts
            .picks
            .update(cx, |picks, cx| picks.link_shared_album(key.to_vec(), audio, before, cx));
    }

    /// What a command that answers the draft of the candidate at `key` starts with: the identity
    /// of its audio and the store of the field with the focus. None for a previous candidate,
    /// whose controls write nothing.
    fn answering(
        &self,
        key: &[u8],
        cx: &mut Context<Self>,
    ) -> Option<(String, Task<Result<(), FieldNotStored>>)> {
        let Some(audio) = self.parts.selection.read(cx).audio_of(key, cx) else {
            tracing::debug!(?key, "A previous candidate's control writes nothing");
            return None;
        };
        Some((audio, (self.parts.commit)(cx)))
    }

    /// Take the candidate off the identification queue, and show its draft once it is off.
    fn cancel_identification(&mut self, key: &[u8], cx: &mut Context<Self>) {
        if !self.selected(key, cx) {
            tracing::debug!(?key, "A previous candidate's Cancel sends nothing");
            return;
        }
        let key = key.to_vec();
        let command = self.parts.importer.clone().cancel_candidate_identification(key.clone());
        let selection = self.parts.selection.clone();
        let on_error = self.parts.on_error.clone();
        send_command(&self.parts.unanswered, command, cx, move |answer, cx| match answer {
            CommandAnswer::Returned(()) => move_pane_of(&selection, &key, PaneMove::Draft, cx),
            CommandAnswer::Failed(error) => on_error(error, cx),
        });
    }
}

impl<I: Importer, H: ImageCore> Render for ImportOnlineMetadataBrowser<I, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().size_full().children(self.drawn.as_ref().map(|drawn| drawn.pane.clone()))
    }
}
