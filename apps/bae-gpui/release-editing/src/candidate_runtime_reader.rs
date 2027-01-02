//! What a pane draws of a candidate's identification, and the calls its search makes.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeLookupChoiceEdit, BridgeSearchQuery};
use bae_gpui_bae_kit_services::{report_command, CandidateIdentifyReads};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::importer::Importer;
use gpui::{App, AppContext, Context, Entity, Subscription, Window};

use crate::{candidate_identify_follower::CandidateIdentifyFollower, ShownCandidate};

/// The last value drawn for a key whose reads had all answered. A pane keeps drawing that value,
/// with its key's reads, until the next key's reads have answered.
pub struct HeldValue<V> {
    held: Option<(Vec<u8>, V)>,
}

impl<V> Default for HeldValue<V> {
    fn default() -> Self {
        Self { held: None }
    }
}

impl<V: Clone> HeldValue<V> {
    /// What to draw for `own`, the value of `key`, while the values of `shown_key` show: `own`
    /// once `key` is the one shown, the last value drawn for `shown_key` until then, and `own`
    /// while nothing has shown.
    pub fn drawn(&mut self, own: V, key: &[u8], shown_key: Option<&[u8]>) -> (Vec<u8>, V) {
        if shown_key == Some(key) {
            self.held = Some((key.to_vec(), own.clone()));
        } else if let Some((held_key, held)) = &self.held {
            if shown_key == Some(held_key.as_slice()) {
                return (held_key.clone(), held.clone());
            }
        }
        (key.to_vec(), own)
    }
}

/// The candidate a pane draws with what its reads answered.
pub struct DrawnCandidate<C> {
    pub key: Vec<u8>,
    pub candidate: C,
    /// None until the reads of the first key have answered.
    pub shown: Option<ShownCandidate>,
}

/// What a candidate's identification is asked of: a watched folder, or a release of the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentifySubject {
    Folder,
    SavedRelease(String),
}

/// What the search's controls ask core to do.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchCall {
    Search(BridgeSearchQuery),
    /// Ask again the catalogs that failed the typed search.
    RetryCatalogs,
    EditLookupChoices(BridgeLookupChoiceEdit),
    IdentifyAgain,
}

/// Reads the identification of the candidate a pane was last given. Dropping it ends its reads.
pub struct CandidateRuntimeReader<C> {
    reads: Rc<dyn CandidateIdentifyReads>,
    unanswered: UnansweredCount,
    follower: Entity<CandidateIdentifyFollower>,
    own: Option<(Vec<u8>, C)>,
    held: HeldValue<C>,
}

impl<C: Clone> CandidateRuntimeReader<C> {
    pub fn new(
        reads: Rc<dyn CandidateIdentifyReads>,
        unanswered: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> Self {
        Self {
            reads,
            unanswered,
            follower: cx.new(|_| CandidateIdentifyFollower::new(on_cancel_error)),
            own: None,
            held: HeldValue::default(),
        }
    }

    /// Run `answered` on `view` each time the reads' answers change.
    pub fn observe_in<V: 'static>(
        &self,
        window: &mut Window,
        cx: &mut Context<V>,
        mut answered: impl FnMut(&mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Subscription {
        cx.observe_in(&self.follower, window, move |view, _, window, cx| answered(view, window, cx))
    }

    /// Show the candidate under its key; none clears the pane.
    pub fn show(&mut self, candidate: Option<(Vec<u8>, C)>, cx: &mut App) {
        let key = candidate.as_ref().map(|(key, _)| key.clone());
        if key.is_none() {
            self.held = HeldValue::default();
        }
        self.own = candidate;
        self.follower.update(cx, |follower, cx| {
            follower.follow(key, self.reads.as_ref(), &self.unanswered, cx)
        });
    }

    /// The candidate to draw, which is the previous one while the given one's reads are out.
    pub fn drawn(&mut self, cx: &App) -> Option<DrawnCandidate<C>> {
        let (key, own) = self.own.as_ref()?;
        let shown = self.follower.read(cx).shown();
        let (key, candidate) =
            self.held.drawn(own.clone(), key, shown.map(|shown| shown.key.as_slice()));
        let shown = shown.filter(|shown| shown.key == key).cloned();
        Some(DrawnCandidate { key, candidate, shown })
    }

    /// Make a call of the candidate drawn under `key`. A previous candidate's controls send
    /// nothing. A call that core refuses reaches `on_error`.
    pub fn send<I: Importer>(
        &self,
        key: &[u8],
        subject: IdentifySubject,
        call: SearchCall,
        importer: Arc<I>,
        on_error: impl FnOnce(BridgeError, &mut App) + 'static,
        cx: &mut App,
    ) {
        if self.own.as_ref().is_none_or(|(own, _)| own != key) {
            tracing::debug!(?key, ?call, "A previous candidate's control sends no call");
            return;
        }
        let key = key.to_vec();
        match (call, subject) {
            (SearchCall::Search(query), _) => {
                self.command(importer.start_candidate_search(key, query), on_error, cx)
            }
            (SearchCall::RetryCatalogs, _) => {
                self.command(importer.retry_candidate_search(key), on_error, cx)
            }
            (SearchCall::EditLookupChoices(edit), IdentifySubject::Folder) => {
                // Core states on the pane what it could not do with the choices.
                self.command(importer.edit_candidate_lookup_choices(key, edit), on_error, cx)
            }
            (SearchCall::EditLookupChoices(edit), IdentifySubject::SavedRelease(release)) => {
                self.command(importer.edit_release_lookup_choices(release, edit), on_error, cx)
            }
            (SearchCall::IdentifyAgain, IdentifySubject::Folder) => {
                self.command(importer.rerun_identify_for_candidate(key), on_error, cx)
            }
            (SearchCall::IdentifyAgain, IdentifySubject::SavedRelease(release)) => {
                self.command(importer.auto_identify_release(release), on_error, cx)
            }
        }
    }

    fn command<T: 'static>(
        &self,
        work: impl std::future::Future<Output = Result<T, BridgeError>> + 'static,
        on_error: impl FnOnce(BridgeError, &mut App) + 'static,
        cx: &mut App,
    ) {
        report_command(&self.unanswered, work, cx, on_error)
    }
}
