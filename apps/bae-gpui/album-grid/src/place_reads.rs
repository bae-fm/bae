//! Where core places the cards the grid follows.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeAlbumPlace, BridgeError, BridgeSortCriterion};
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGrouping};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, ScreenSubscription, UnansweredCount};
use gpui::{Context, EventEmitter};

/// A card in one order of the album list.
#[derive(Clone, Debug, PartialEq)]
pub struct AlbumPlaceRequest {
    pub sort: Vec<BridgeSortCriterion>,
    pub grouping: AlbumGrouping,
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

/// One live read for each card the grid follows, however many reasons it has
/// to follow it. It emits each failure once.
pub struct AlbumPlaceReads {
    open: Open,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    reads: Vec<PlaceRead>,
}

impl EventEmitter<BridgeError> for AlbumPlaceReads {}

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
                    Delivery::Changed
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
