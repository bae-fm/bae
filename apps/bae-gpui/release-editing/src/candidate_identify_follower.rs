//! Follows the five reads of one candidate's identification and typed search.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCandidateCards, BridgeCandidateRuntimeSnapshot, BridgeError, BridgeSearchCards,
    BridgeSearchHead, BridgeSearchSources,
};
use bae_gpui_bae_kit_services::CandidateIdentifyReads;
use bae_gpui_bae_kit_store::{
    Delivery, PulledSubscription, PulledValues, ScreenSubscription, UnansweredCount,
};
use gpui::Context;

/// A key's typed search: the head with the clues the form suggests, each source's part and the
/// match cards, each as its read last answered. The sources and the cards are empty while the key
/// holds no typed search.
#[derive(Debug, Clone)]
pub struct CandidateSearchRead {
    pub head: Result<BridgeSearchHead, BridgeError>,
    pub sources: Result<BridgeSearchSources, BridgeError>,
    pub cards: Result<BridgeSearchCards, BridgeError>,
}

/// What one key's pane shows of identification, each part as its read last answered: what is in
/// flight for it, the match cards of its identify state and its search.
#[derive(Debug, Clone)]
pub struct CandidateIdentifyRead {
    pub runtime: Result<BridgeCandidateRuntimeSnapshot, BridgeError>,
    pub cards: Result<BridgeCandidateCards, BridgeError>,
    pub search: CandidateSearchRead,
}

/// The key whose values show, which is the previous key until the reads of the followed one have
/// answered.
#[derive(Debug, Clone)]
pub struct ShownCandidate {
    pub key: Vec<u8>,
    pub read: CandidateIdentifyRead,
}

type Answer<V> = Option<Result<V, BridgeError>>;

/// What the followed key's reads have answered so far.
#[derive(Default)]
struct Answers {
    runtime: Answer<BridgeCandidateRuntimeSnapshot>,
    cards: Answer<BridgeCandidateCards>,
    head: Answer<BridgeSearchHead>,
    sources: Answer<BridgeSearchSources>,
    search_cards: Answer<BridgeSearchCards>,
}

impl Answers {
    /// The five parts, once each read has answered.
    fn read(&self) -> Option<CandidateIdentifyRead> {
        let (Some(runtime), Some(cards), Some(head), Some(sources), Some(found)) =
            (&self.runtime, &self.cards, &self.head, &self.sources, &self.search_cards)
        else {
            return None;
        };
        Some(CandidateIdentifyRead {
            runtime: runtime.clone(),
            cards: cards.clone(),
            search: CandidateSearchRead {
                head: head.clone(),
                sources: sources.clone(),
                cards: found.clone(),
            },
        })
    }
}

struct Followed {
    key: Vec<u8>,
    answers: Answers,
    reads: [ScreenSubscription; 5],
}

/// Shows the five values of a new key together once all of them have answered, and the previous
/// key's until then. After that each read changes its own part. Dropping the follower ends its
/// reads.
pub(crate) struct CandidateIdentifyFollower {
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    followed: Option<Followed>,
    shown: Option<ShownCandidate>,
}

impl CandidateIdentifyFollower {
    pub(crate) fn new(on_cancel_error: impl Fn(BridgeError) + 'static) -> Self {
        Self { on_cancel_error: Rc::new(on_cancel_error), followed: None, shown: None }
    }

    pub(crate) fn shown(&self) -> Option<&ShownCandidate> {
        self.shown.as_ref()
    }

    /// Follow the reads of `key` in place of the previous key's; none clears what shows.
    pub(crate) fn follow(
        &mut self,
        key: Option<Vec<u8>>,
        reads: &dyn CandidateIdentifyReads,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        if self.followed.as_ref().map(|followed| &followed.key) == key.as_ref() {
            return;
        }
        let Some(key) = key else {
            self.followed = None;
            if self.shown.take().is_some() {
                cx.notify();
            }
            return;
        };
        let mut followed = Followed {
            key: key.clone(),
            answers: Answers::default(),
            reads: std::array::from_fn(|_| ScreenSubscription::default()),
        };
        let [runtime, cards, head, sources, found] = &mut followed.reads;
        self.read(
            runtime,
            reads.candidate_runtime(key.clone()),
            unanswered,
            cx,
            |answers, answer| answers.runtime = Some(answer),
        );
        self.read(cards, reads.candidate_cards(key.clone()), unanswered, cx, |answers, answer| {
            answers.cards = Some(answer)
        });
        self.read(
            head,
            reads.candidate_search_head(key.clone()),
            unanswered,
            cx,
            |answers, answer| answers.head = Some(answer),
        );
        self.read(
            sources,
            reads.candidate_search_sources(key.clone()),
            unanswered,
            cx,
            |answers, answer| answers.sources = Some(answer),
        );
        self.read(found, reads.candidate_search_cards(key), unanswered, cx, |answers, answer| {
            answers.search_cards = Some(answer)
        });
        self.followed = Some(followed);
    }

    fn read<V: 'static>(
        &self,
        subscription: &mut ScreenSubscription,
        source: Arc<PulledValues<V>>,
        unanswered: &UnansweredCount,
        cx: &Context<Self>,
        store: fn(&mut Answers, Result<V, BridgeError>),
    ) where
        PulledValues<V>: PulledSubscription<Value = V>,
    {
        let on_cancel_error = self.on_cancel_error.clone();
        subscription.start_filtered(
            source,
            unanswered,
            cx,
            move |follower: &mut Self, answer| {
                let Some(followed) = &mut follower.followed else { return Delivery::Stale };
                store(&mut followed.answers, answer);
                follower.publish()
            },
            move |error| on_cancel_error(error),
        );
    }

    fn publish(&mut self) -> Delivery {
        let Some(followed) = &self.followed else { return Delivery::Unchanged };
        let Some(read) = followed.answers.read() else { return Delivery::Unchanged };
        self.shown = Some(ShownCandidate { key: followed.key.clone(), read });
        Delivery::Changed
    }
}
