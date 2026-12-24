//! Find online for a folder, over the reads of the candidate the window has selected.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCandidateImportStatus, BridgeCandidateStage, BridgeConfig, BridgeError,
    BridgeImportCandidateHead, BridgePaneOutcome, BridgePressingLink,
};
use bae_gpui_bae_kit_services::{answer_command, CandidateIdentifyReads, CommandAnswer, ImageCore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, PaneMove},
    candidate_picks::CandidatePicks,
    commit_fields::CommitFields,
    desktop_subscriptions::{move_pane_of, ImportSelectionObservation},
    importer::Importer,
};
use gpui::{
    div, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled,
    Subscription, Window,
};

use crate::{
    pressing_actions::OpenLink, CandidateRuntimeReader, FindOnlineHost, FindOnlineWindow,
    GpuiFindOnlineContainer, IdentifySubject, SearchCall, ShownFindOnline, ShownPick,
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
    key: Vec<u8>,
    pane: Entity<GpuiFindOnlineContainer<H>>,
}

/// One folder's Find online pane at a time, with what is in flight for it. The previous
/// folder's pane stays until the next one's reads have answered, its controls inert.
pub struct ImportOnlineMetadataBrowser<I: Importer, H: ImageCore> {
    parts: FindOnlineBrowserParts<I, H>,
    reader: CandidateRuntimeReader<BrowserCandidate>,
    drawn: Option<DrawnPane<H>>,
    /// Follows the head of the selected folder, which the selection replaces.
    head: Option<(Vec<u8>, Subscription)>,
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
                browser.refresh(window, cx)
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
            Some((key, candidate)) => {
                if self.head.as_ref().is_none_or(|(followed, _)| followed != key) {
                    let subscription =
                        cx.observe_in(&candidate.head, window, |browser, _, window, cx| {
                            browser.refresh(window, cx)
                        });
                    self.head = Some((key.clone(), subscription));
                }
            }
            None => self.head = None,
        }
        self.reader.show(shown, cx);
        self.refresh(window, cx);
    }

    /// Show the pane what the reads and the stores now say of the candidate it draws.
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drawn) = self.reader.drawn(cx) else {
            if self.drawn.take().is_some() {
                cx.notify();
            }
            return;
        };
        let selected = self.parts.selection.read(cx).shown(cx).map(|shown| shown.key.clone());
        let previous = selected.as_ref() != Some(&drawn.key);
        let head = drawn.candidate.head.read(cx).clone();
        let picks = self.parts.picks.read(cx);
        let pick = ShownPick {
            loading: picks
                .loading_pick(&drawn.key)
                .map(|loading| (loading.release.clone(), loading.step.cloned())),
            failure: picks.failure(&drawn.key).cloned(),
        };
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
            pick,
            importing: head.is_some_and(|head| {
                matches!(
                    head.import_status,
                    Some(
                        BridgeCandidateImportStatus::Importing { .. }
                            | BridgeCandidateImportStatus::Complete { .. }
                    )
                )
            }),
            enabled: !previous,
            has_source: false,
            shows_discogs_bar: false,
        };
        match &self.drawn {
            Some(pane) if pane.key == drawn.key => {
                pane.pane.update(cx, |pane, cx| pane.show(shown, window, cx));
            }
            _ => self.open(drawn.key, drawn.candidate.state, shown, window, cx),
        }
        cx.notify();
    }

    /// A new candidate's pane, whose controls act on that candidate.
    fn open(
        &mut self,
        key: Vec<u8>,
        state: Entity<CandidatePaneState>,
        shown: ShownFindOnline,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let host = self.host(&key, cx);
        let parts = self.parts.window.clone();
        let config = self.parts.config.clone();
        let pane = cx
            .new(|cx| GpuiFindOnlineContainer::new(state, host, parts, config, shown, window, cx));
        self.drawn = Some(DrawnPane { key, pane });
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
        let answer = |answered: fn(&mut Self, Vec<u8>, &mut Context<Self>)| -> WindowAction {
            let (browser, key) = (browser.clone(), key.to_vec());
            Rc::new(move |_, cx| {
                drop(browser.update(cx, |browser, cx| answered(browser, key.clone(), cx)));
            })
        };
        let back = {
            let (selection, key) = (self.parts.selection.clone(), key.to_vec());
            move |_: &mut Window, cx: &mut App| move_pane_of(&selection, &key, PaneMove::Draft, cx)
        };
        FindOnlineHost {
            back: Some(Rc::new(back)),
            cancel_identification: Some(answer(Self::cancel_identification)),
            keep_own_draft: Some(answer(Self::keep_own_draft)),
            link_shared_album: Some(answer(Self::link_shared_album)),
            open_settings: self.parts.open_settings.clone(),
            call: Rc::new(call),
            pick: Rc::new(pick),
            open_link: self.parts.open_link.clone(),
        }
    }

    /// Whether `key` is the candidate the window has selected, which alone the pane's controls
    /// act on.
    fn selected(&self, key: &[u8], cx: &App) -> bool {
        self.parts.selection.read(cx).shown(cx).is_some_and(|shown| shown.key == key)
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
        let Some(audio) = self.parts.selection.read(cx).audio_of(key, cx) else {
            tracing::debug!(?key, "A previous candidate's row picks nothing");
            return;
        };
        let before = (self.parts.commit)(cx);
        self.parts.picks.update(cx, |picks, cx| picks.pick(key.to_vec(), audio, link, before, cx));
    }

    /// Keep the candidate's own draft over what its lookup offered.
    fn keep_own_draft(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
        if !self.selected(&key, cx) {
            return;
        }
        let before = (self.parts.commit)(cx);
        let importer = self.parts.importer.clone();
        let asked = key.clone();
        let command = async move {
            before.await?;
            importer.keep_candidate_draft(asked).await
        };
        self.return_to_draft(key, command, cx);
    }

    /// Link the candidate to the album the offered pressings are of, its pressing unknown.
    fn link_shared_album(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
        if !self.selected(&key, cx) {
            return;
        }
        let before = (self.parts.commit)(cx);
        let importer = self.parts.importer.clone();
        let asked = key.clone();
        let command = async move {
            before.await?;
            importer.link_candidate_shared_album(asked).await
        };
        self.return_to_draft(key, command, cx);
    }

    /// Show the draft once core holds what `command` asked of it. A command core could not do
    /// is stated on the pane from what core stored.
    fn return_to_draft(
        &mut self,
        key: Vec<u8>,
        command: impl std::future::Future<Output = Result<BridgePaneOutcome, BridgeError>> + 'static,
        cx: &mut Context<Self>,
    ) {
        answer_command(
            &self.parts.unanswered,
            command,
            cx,
            move |browser, answer, cx| match answer {
                CommandAnswer::Returned(BridgePaneOutcome::Done) => {
                    move_pane_of(&browser.parts.selection, &key, PaneMove::Draft, cx)
                }
                CommandAnswer::Returned(BridgePaneOutcome::Failed) => {}
                CommandAnswer::Failed(error) => (browser.parts.on_error)(error, cx),
            },
        )
        .detach();
    }

    /// Take the candidate off the identification queue, and show its draft once it is off.
    fn cancel_identification(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
        if !self.selected(&key, cx) {
            return;
        }
        let command = self.parts.importer.clone().cancel_candidate_identification(key.clone());
        answer_command(
            &self.parts.unanswered,
            command,
            cx,
            move |browser, answer, cx| match answer {
                CommandAnswer::Returned(()) => {
                    move_pane_of(&browser.parts.selection, &key, PaneMove::Draft, cx)
                }
                CommandAnswer::Failed(error) => (browser.parts.on_error)(error, cx),
            },
        )
        .detach();
    }
}

impl<I: Importer, H: ImageCore> Render for ImportOnlineMetadataBrowser<I, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().size_full().children(self.drawn.as_ref().map(|drawn| drawn.pane.clone()))
    }
}
