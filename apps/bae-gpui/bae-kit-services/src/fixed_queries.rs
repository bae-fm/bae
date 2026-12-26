use std::{
    future::poll_fn,
    ops::RangeInclusive,
    sync::{Arc, Mutex},
    task::{Poll, Waker},
};

use bae_gpui_bae_kit::{BridgeError, BridgeRowsOnScreen, Visible, WindowSpan};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{
    BridgeListQueries, KeyedDetailDelivery, KeyedDetailQuery, LibraryListCount, ListViewDelivery,
    ListViewQuery,
};

struct Open<R> {
    pending: Option<R>,
    waiter: Option<Waker>,
}

struct Requests<R>(Mutex<Option<Open<R>>>);

impl<R> Requests<R> {
    fn new(first: R) -> Arc<Self> {
        Arc::new(Self(Mutex::new(Some(Open { pending: Some(first), waiter: None }))))
    }

    fn request(&self, request: R) -> Result<(), BridgeError> {
        let waker = {
            let mut state = self.0.lock().unwrap();
            let open = state.as_mut().ok_or(BridgeError::Cancelled)?;
            open.pending = Some(request);
            open.waiter.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        Ok(())
    }

    async fn take(&self) -> Result<R, BridgeError> {
        poll_fn(|cx| {
            let mut state = self.0.lock().unwrap();
            let Some(open) = state.as_mut() else {
                return Poll::Ready(Err(BridgeError::Cancelled));
            };
            if let Some(request) = open.pending.take() {
                return Poll::Ready(Ok(request));
            }
            open.waiter = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }

    fn close(&self) {
        let open = self.0.lock().unwrap().take();
        if let Some(waker) = open.and_then(|open| open.waiter) {
            waker.wake();
        }
    }
}

fn fixed_read<R, V>(
    requests: Arc<Requests<R>>,
    answer: impl Fn(R) -> V + Send + Sync + 'static,
) -> Arc<PulledValues<V>>
where
    R: Send + 'static,
    V: 'static,
{
    let answer = Arc::new(answer);
    let end = requests.clone();
    PulledValues::new(
        move || {
            let requests = requests.clone();
            let answer = answer.clone();
            async move { requests.take().await.map(|request| answer(request)) }
        },
        move || {
            end.close();
            std::future::ready(Ok(()))
        },
    )
}

/// A fixed screen answer for previews and tests.
pub fn fixed_value<V: Clone + Send + Sync + 'static>(value: V) -> Arc<PulledValues<V>> {
    fixed_read(Requests::new(()), move |()| value.clone())
}

impl<Id: Send + 'static, V: 'static> KeyedDetailQuery<Id, V> {
    pub fn fixed(id: Id, lookup: impl Fn(&Id) -> Option<V> + Send + Sync + 'static) -> Self {
        let requests = Requests::new(id);
        let values = fixed_read(requests.clone(), move |id| {
            let value = lookup(&id);
            KeyedDetailDelivery { id: Some(id), value }
        });
        Self { set_id: Box::new(move |id| requests.request(id)), values }
    }
}

impl<Row, Extra, Sections> BridgeListQueries<Row, Extra, Sections>
where
    Row: Clone + Send + Sync + 'static,
    Extra: Clone + Send + Sync + 'static,
    Sections: Clone + Send + Sync + 'static,
{
    /// Read slices of the fixture's rows in their given order.
    pub fn fixed(rows: Vec<Row>, items: usize, extra: Extra, sections: Option<Sections>) -> Self {
        let count = LibraryListCount { rows: rows.len(), items, extra };
        let rows: Arc<[Row]> = rows.into();
        let sections = sections.map(
            |sections| -> Box<dyn Fn() -> Result<Arc<PulledValues<Sections>>, BridgeError>> {
                Box::new(move || Ok(fixed_value(sections.clone())))
            },
        );
        Self {
            view: Box::new(move |shown: BridgeRowsOnScreen| {
                let requests = Requests::new(shown.first..=shown.last);
                let rows = rows.clone();
                let values = fixed_read(requests.clone(), move |range: RangeInclusive<u64>| {
                    let visible = Visible::new(*range.start(), *range.end());
                    let window = WindowSpan::around(visible).positions_in(rows.len());
                    ListViewDelivery {
                        start: window.start,
                        rows: rows[window].to_vec(),
                        top_row_moved_by: 0,
                        shown: None,
                        marked: Vec::new(),
                        groups: Vec::new(),
                    }
                });
                let set_visible = Box::new(move |shown: BridgeRowsOnScreen| {
                    // A report can race the fixed query's cancellation.
                    drop(requests.request(shown.first..=shown.last));
                });
                Ok(ListViewQuery { set_visible, set_marks: Box::new(|_| {}), values })
            }),
            count: Box::new(move || Ok(fixed_value(count.clone()))),
            sections,
        }
    }
}
