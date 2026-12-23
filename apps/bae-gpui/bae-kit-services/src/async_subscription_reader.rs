use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{
    Delivery, PendingAnswer, PulledSubscription, PulledValues, ScreenSubscription, SubscriptionEnd,
    UnansweredCount,
};
use gpui::Context;

pub struct AsyncSubscriptionReader<V> {
    value: Option<V>,
    opening: Option<(Rc<()>, PendingAnswer)>,
    read: ScreenSubscription,
}

impl<V> Default for AsyncSubscriptionReader<V> {
    fn default() -> Self {
        Self { value: None, opening: None, read: ScreenSubscription::default() }
    }
}

impl<V: PartialEq + 'static> AsyncSubscriptionReader<V> {
    pub fn value(&self) -> Option<&V> {
        self.value.as_ref()
    }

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
                            move |owner, answer, cx| match answer {
                                Ok(next) if slot(owner).value.as_ref() == Some(&next) => {
                                    Delivery::Unchanged
                                }
                                Ok(next) => {
                                    slot(owner).value = Some(next);
                                    Delivery::Changed
                                }
                                Err(error) => {
                                    on_error(owner, error, cx);
                                    Delivery::Changed
                                }
                            },
                            |_| {},
                            move |error| on_cancel_error(error),
                        ),
                        Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
                        Err(error) => {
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

    pub fn suspend(&mut self) -> SubscriptionEnd {
        self.opening.take();
        self.read.stop()
    }

    pub fn close(&mut self) -> SubscriptionEnd {
        self.value = None;
        self.suspend()
    }
}
