use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{bridge_words::DisplayError, BridgeError};
use bae_gpui_bae_kit_store::{
    Delivery, PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::Context;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyedDetailDelivery<Id, V> {
    pub id: Option<Id>,
    pub value: Option<V>,
}

pub struct KeyedDetailQuery<Id, V> {
    pub set_id: Box<dyn Fn(Id) -> Result<(), BridgeError>>,
    pub values: Arc<PulledValues<KeyedDetailDelivery<Id, V>>>,
}

impl<Id, V> KeyedDetailQuery<Id, V> {
    pub fn start_at(self, id: Id) -> Result<Self, BridgeError> {
        (self.set_id)(id)?;
        Ok(self)
    }
}

/// The [`KeyedDetailQuery`] over one of the bridge's live reads of one item, whose answer names
/// the item in `id` and has its `value`. With an id, the read starts at that item.
macro_rules! detail {
    ($source:expr) => {{
        let source = $source;
        let target = source.clone();
        let cancel = source.clone();
        crate::KeyedDetailQuery {
            set_id: Box::new(move |id| target.set_id(id)),
            values: bae_gpui_bae_kit_store::PulledValues::new(
                move || {
                    let read = source.clone();
                    async move {
                        let answer = read.next().await?;
                        Ok(crate::KeyedDetailDelivery { id: answer.id, value: answer.value })
                    }
                },
                move || cancel.clone().cancel(),
            ),
        }
    }};
    ($source:expr, $id:expr) => {
        crate::detail_reader::detail!($source).start_at($id)
    };
}
pub(crate) use detail;

/// A pane retains its subscription while moving between items and replaces it on retry.
pub struct KeyedDetailReader<Id, V> {
    target: Rc<RefCell<Option<Id>>>,
    query: Option<KeyedDetailQuery<Id, V>>,
    read: ScreenSubscription,
}

impl<Id, V> Default for KeyedDetailReader<Id, V> {
    fn default() -> Self {
        Self { target: Rc::default(), query: None, read: ScreenSubscription::default() }
    }
}

impl<Id: Clone + PartialEq + 'static, V: 'static> KeyedDetailReader<Id, V> {
    pub fn show<T: 'static>(
        &mut self,
        id: Id,
        open: impl FnOnce(&Id) -> Result<KeyedDetailQuery<Id, V>, BridgeError>,
        count: &UnansweredCount,
        cx: &Context<T>,
        mut receive: impl FnMut(&mut T, Id, Result<Option<V>, BridgeError>) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) -> Result<(), BridgeError> {
        self.show_filtered(
            id,
            open,
            count,
            cx,
            move |owner, id, answer| {
                receive(owner, id, answer);
                Delivery::Changed
            },
            on_cancel_error,
        )
    }

    pub(crate) fn show_filtered<T: 'static>(
        &mut self,
        id: Id,
        open: impl FnOnce(&Id) -> Result<KeyedDetailQuery<Id, V>, BridgeError>,
        count: &UnansweredCount,
        cx: &Context<T>,
        mut receive: impl FnMut(&mut T, Id, Result<Option<V>, BridgeError>) -> Delivery + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) -> Result<(), BridgeError> {
        self.show_with_context(
            id,
            open,
            count,
            cx,
            move |owner, id, answer, _| receive(owner, id, answer),
            on_cancel_error,
        )
    }

    pub fn show_with_context<T: 'static>(
        &mut self,
        id: Id,
        open: impl FnOnce(&Id) -> Result<KeyedDetailQuery<Id, V>, BridgeError>,
        count: &UnansweredCount,
        cx: &Context<T>,
        mut receive: impl FnMut(&mut T, Id, Result<Option<V>, BridgeError>, &mut Context<T>) -> Delivery
            + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) -> Result<(), BridgeError> {
        if let Some(query) = self.query.as_ref().filter(|_| self.read.is_running()) {
            if self.target.borrow().as_ref() != Some(&id) {
                let moved = (query.set_id)(id.clone());
                self.target.replace(Some(id));
                if let Err(error) = moved {
                    drop(self.read.stop());
                    self.query = None;
                    return Err(error);
                }
                self.read.expect_answer(count);
            }
            return Ok(());
        }

        let result = open(&id);
        self.target.replace(Some(id));
        let query = result?;
        let target = self.target.clone();
        self.read.start_with_context(
            query.values.clone(),
            count,
            cx,
            move |owner, answer, cx| {
                let Some(id) = target.borrow().clone() else { return Delivery::Stale };
                match answer {
                    Ok(delivery) if delivery.id.as_ref() == Some(&id) => {
                        receive(owner, id, Ok(delivery.value), cx)
                    }
                    Err(error) => receive(owner, id, Err(error), cx),
                    Ok(_) => Delivery::Stale,
                }
            },
            |_| {},
            on_cancel_error,
        );
        self.query = Some(query);
        Ok(())
    }

    /// Open a new read for the item the pane still shows.
    pub fn retry<T: 'static>(
        &mut self,
        open: impl FnOnce(&Id) -> Result<KeyedDetailQuery<Id, V>, BridgeError>,
        count: &UnansweredCount,
        cx: &Context<T>,
        receive: impl FnMut(&mut T, Id, Result<Option<V>, BridgeError>) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) -> Result<(), BridgeError> {
        let id = self.target.borrow().clone();
        let Some(id) = id else { return Ok(()) };
        drop(self.close());
        self.show(id, open, count, cx, receive, on_cancel_error)
    }

    pub fn close(&mut self) -> SubscriptionEnd {
        self.target.replace(None);
        self.query.take();
        self.read.stop()
    }
}

pub type DetailReader<V> = KeyedDetailReader<String, V>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryProjectionState<V> {
    answer: Option<Option<V>>,
    error: Option<DisplayError>,
}

impl<V> Default for LibraryProjectionState<V> {
    fn default() -> Self {
        Self { answer: None, error: None }
    }
}

impl<V> LibraryProjectionState<V> {
    /// The answer so far. An answered absence carries an empty inner option.
    pub fn answer(&self) -> Option<Option<&V>> {
        self.answer.as_ref().map(Option::as_ref)
    }

    pub fn error(&self) -> Option<&DisplayError> {
        self.error.as_ref()
    }

    /// The read answered that the library holds no such item, and has not failed since.
    pub fn answered_missing(&self) -> bool {
        self.error.is_none() && matches!(self.answer, Some(None))
    }

    pub(crate) fn set_error(&mut self, error: Option<DisplayError>) {
        self.error = error;
    }

    pub fn apply(&mut self, answer: Result<Option<V>, DisplayError>) {
        match answer {
            Ok(value) => {
                self.answer = Some(value);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Take what the same read answered into `held` while this state stayed as it was: the
    /// answer, when it gave one, and the failure, when it has not answered since it failed.
    pub(crate) fn catch_up(&mut self, held: Self) {
        if held.answer.is_some() {
            self.answer = held.answer;
            self.error = None;
        }
        if held.error.is_some() {
            self.error = held.error;
        }
    }
}
