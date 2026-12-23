//! Where core places the cards the grid follows.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeAlbumPlace, BridgeError, BridgeSortCriterion};
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGrouping};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, ScreenSubscription, UnansweredCount};
use gpui::{Context, EventEmitter};

/// The order of the album list.
#[derive(Clone, Debug, PartialEq)]
pub struct AlbumOrder {
    pub sort: Vec<BridgeSortCriterion>,
    pub grouping: AlbumGrouping,
}

/// A card in one order of the album list.
#[derive(Clone, Debug, PartialEq)]
pub struct AlbumPlaceRequest {
    pub order: AlbumOrder,
    pub card: AlbumCard,
}

/// A place, none when the order holds no such card, or why the read failed.
pub type AlbumPlaceAnswer = Result<Option<BridgeAlbumPlace>, BridgeError>;

type Open = Box<dyn Fn(&AlbumPlaceRequest) -> Arc<PulledValues<Option<BridgeAlbumPlace>>>>;

struct PlaceRead {
    request: AlbumPlaceRequest,
    _subscription: ScreenSubscription,
    answer: Option<AlbumPlaceAnswer>,
}

/// The read of a card answered: a place, or a failure.
pub struct AlbumPlaceAnswered(pub AlbumPlaceRequest);

/// One live read for each card the grid follows, however many reasons it has
/// to follow it. It emits each failure once. It tells of an answer by an event
/// and never by a notification: GPUI redraws a view that read an entity which
/// notifies, and most answers move nothing the grid draws.
pub struct AlbumPlaceReads {
    open: Open,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    reads: Vec<PlaceRead>,
}

impl EventEmitter<BridgeError> for AlbumPlaceReads {}
impl EventEmitter<AlbumPlaceAnswered> for AlbumPlaceReads {}

impl AlbumPlaceReads {
    pub fn new(
        open: impl Fn(&AlbumPlaceRequest) -> Arc<PulledValues<Option<BridgeAlbumPlace>>> + 'static,
        unanswered: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            open: Box::new(open),
            unanswered,
            on_cancel_error: Rc::new(on_cancel_error),
            reads: Vec::new(),
        }
    }

    /// Read each of `wanted`, once each, and end the reads of other cards.
    pub fn follow(&mut self, wanted: &[AlbumPlaceRequest], cx: &mut Context<Self>) {
        self.reads.retain(|read| wanted.contains(&read.request));
        for request in wanted {
            if self.reads.iter().any(|read| read.request == *request) {
                continue;
            }
            let mut subscription = ScreenSubscription::default();
            let answered = request.clone();
            let on_cancel_error = self.on_cancel_error.clone();
            subscription.start_with_context(
                (self.open)(request),
                &self.unanswered,
                cx,
                move |places: &mut Self, answer, cx| {
                    let Some(read) = places.reads.iter_mut().find(|read| read.request == answered)
                    else {
                        return Delivery::Stale;
                    };
                    if let Err(error) = &answer {
                        cx.emit(error.clone());
                    }
                    read.answer = Some(answer);
                    cx.emit(AlbumPlaceAnswered(answered.clone()));
                    Delivery::Unchanged
                },
                |_| {},
                move |error| on_cancel_error(error),
            );
            self.reads.push(PlaceRead {
                request: request.clone(),
                _subscription: subscription,
                answer: None,
            });
        }
    }

    /// The latest answer for `request`, none while core has given none.
    pub fn answer(&self, request: &AlbumPlaceRequest) -> Option<&AlbumPlaceAnswer> {
        self.reads.iter().find(|read| read.request == *request)?.answer.as_ref()
    }
}
