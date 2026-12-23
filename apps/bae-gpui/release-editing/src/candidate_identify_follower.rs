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
/// match cards. The sources and the cards are empty while the key holds no typed search.
#[derive(Debug, Clone)]
pub struct CandidateSearchRead {
    pub head: BridgeSearchHead,
    pub sources: BridgeSearchSources,
    pub cards: BridgeSearchCards,
}

/// What one key's pane shows of identification: what is in flight for it, the match cards of its
/// identify state and its search.
#[derive(Debug, Clone)]
pub struct CandidateIdentifyRead {
    pub runtime: BridgeCandidateRuntimeSnapshot,
    pub cards: BridgeCandidateCards,
    pub search: CandidateSearchRead,
}

/// The key whose values show, which is the previous key until the reads of the followed one have
/// answered.
#[derive(Debug, Clone)]
pub struct ShownCandidate {
    pub key: Vec<u8>,
    /// The key's values; none when a read failed before all five had answered.
    pub read: Option<CandidateIdentifyRead>,
    /// Why one of the key's reads failed.
    pub failure: Option<BridgeError>,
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
    /// The five values, once each read's last answer is one.
    fn read(&self) -> Option<CandidateIdentifyRead> {
        let (
            Some(Ok(runtime)),
            Some(Ok(cards)),
            Some(Ok(head)),
            Some(Ok(sources)),
            Some(Ok(found)),
        ) = (&self.runtime, &self.cards, &self.head, &self.sources, &self.search_cards)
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

    fn failure(&self) -> Option<BridgeError> {
        fn of<V>(answer: &Answer<V>) -> Option<&BridgeError> {
            answer.as_ref()?.as_ref().err()
        }
        of(&self.runtime)
            .or_else(|| of(&self.cards))
            .or_else(|| of(&self.head))
            .or_else(|| of(&self.sources))
            .or_else(|| of(&self.search_cards))
            .cloned()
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
        self.followed = Some(Followed {
            key: key.clone(),
            answers: Answers::default(),
            reads: std::array::from_fn(|_| ScreenSubscription::default()),
        });
        self.read(0, reads.candidate_runtime(key.clone()), unanswered, cx, |answers, answer| {
            answers.runtime = Some(answer)
        });
        self.read(1, reads.candidate_cards(key.clone()), unanswered, cx, |answers, answer| {
            answers.cards = Some(answer)
        });
        self.read(
            2,
            reads.candidate_search_head(key.clone()),
            unanswered,
            cx,
            |answers, answer| answers.head = Some(answer),
        );
        self.read(
            3,
            reads.candidate_search_sources(key.clone()),
            unanswered,
            cx,
            |answers, answer| answers.sources = Some(answer),
        );
        self.read(4, reads.candidate_search_cards(key), unanswered, cx, |answers, answer| {
            answers.search_cards = Some(answer)
        });
    }

    fn read<V: 'static>(
        &mut self,
        slot: usize,
        source: Arc<PulledValues<V>>,
        unanswered: &UnansweredCount,
        cx: &Context<Self>,
        store: fn(&mut Answers, Result<V, BridgeError>),
    ) where
        PulledValues<V>: PulledSubscription<Value = V>,
    {
        let Some(followed) = &mut self.followed else { return };
        let on_cancel_error = self.on_cancel_error.clone();
        followed.reads[slot].start_filtered(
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
        let read = followed.answers.read();
        let failure = followed.answers.failure();
        if read.is_none() && failure.is_none() {
            return Delivery::Unchanged;
        }
        // A read that fails after the key showed leaves the key's values beside its failure.
        let kept = self.shown.take().filter(|shown| shown.key == followed.key);
        self.shown = Some(ShownCandidate {
            key: followed.key.clone(),
            read: read.or_else(|| kept.and_then(|shown| shown.read)),
            failure,
        });
        Delivery::Changed
    }
}
