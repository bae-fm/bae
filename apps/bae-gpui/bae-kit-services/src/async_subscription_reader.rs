use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{
    PendingAnswer, PulledSubscription, PulledValues, ScreenSubscription, SubscriptionEnd,
    UnansweredCount,
};
use gpui::Context;

use crate::SettingsAnswer;

/// One live read whose source opens asynchronously. It keeps the last value and why the read
/// failed, if it has failed since. The next value replaces a failure.
pub struct AsyncSubscriptionReader<V> {
    answer: SettingsAnswer<V>,
    opening: Option<(Rc<()>, PendingAnswer)>,
    read: ScreenSubscription,
}

impl<V> Default for AsyncSubscriptionReader<V> {
    fn default() -> Self {
        Self {
            answer: SettingsAnswer::default(),
            opening: None,
            read: ScreenSubscription::default(),
        }
    }
}

impl<V: PartialEq + 'static> AsyncSubscriptionReader<V> {
    /// The last value read, which a failure leaves for a view that shows it beside the failure.
    pub fn value(&self) -> Option<&V> {
        self.answer.value()
    }

    /// The failure, or else the value, or none before the first answer.
    pub fn answer(&self) -> Option<Result<&V, &BridgeError>> {
        self.answer.answer()
    }

    /// Open the read `open` starts in place of the one before it. `on_error` hears each failure
    /// that differs from the one before it.
    pub fn open<T: 'static>(
        &mut self,
        open: impl Future<Output = Result<Arc<PulledValues<V>>, BridgeError>> + 'static,
        count: &UnansweredCount,
        cx: &Context<T>,
        slot: impl Fn(&mut T) -> &mut Self + 'static,
        mut on_error: impl FnMut(&mut T, BridgeError, &mut Context<T>) + 'static,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) {
        drop(self.suspend());
        let key = Rc::new(());
        let current = Rc::downgrade(&key);
        self.opening = Some((key, count.begin()));
        let count = count.clone();
        let on_cancel_error = Rc::new(on_cancel_error);
        let late_cancel_error = on_cancel_error.clone();
        // Let the open return so a superseded request can cancel the source it acquired.
        cx.spawn(async move |weak, cx| {
            let mut answer = Some(open.await);
            if current.strong_count() > 0 {
                let result = weak.update(cx, |owner, cx| {
                    let Some(answer) = answer.take() else { return };
                    slot(owner).opening.take();
                    match answer {
                        Ok(values) => slot(owner).read.start_with_context(
                            values,
                            &count,
                            cx,
                            move |owner, answer, cx| {
                                let mut failure = None;
                                let delivery = slot(owner)
                                    .answer
                                    .receive(answer, |error| failure = Some(error.clone()));
                                if let Some(error) = failure {
                                    on_error(owner, error, cx);
                                }
                                delivery
                            },
                            |_| {},
                            move |error| on_cancel_error(error),
                        ),
                        Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
                        Err(error) => {
                            slot(owner).answer.receive(Err(error.clone()), |_| {});
                            on_error(owner, error, cx);
                            cx.notify();
                        }
                    }
                });
                if result.is_ok() {
                    return;
                }
            }
            if let Some(Ok(source)) = answer {
                match source.cancel().await {
                    Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
                    Err(error) => late_cancel_error(error),
                }
            }
        })
        .detach();
    }

    /// Stop the read, which keeps its last value. The stopped read's failure goes with it.
    pub fn suspend(&mut self) -> SubscriptionEnd {
        self.answer.clear_failure();
        self.opening.take();
        self.read.stop()
    }

    pub fn close(&mut self) -> SubscriptionEnd {
        self.answer = SettingsAnswer::default();
        self.suspend()
    }
}
