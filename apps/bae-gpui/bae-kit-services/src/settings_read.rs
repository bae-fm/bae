use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{diagnostics::report_bug, BridgeError, BridgeErrorCategory, BugReporter};
use bae_gpui_bae_kit_store::{
    Delivery, PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::Context;

use crate::SectionLoad;

/// What a live read has answered: the last value that core confirmed, and why the read failed,
/// if it has failed since.
pub struct SettingsAnswer<V> {
    value: Option<V>,
    error: Option<BridgeError>,
}

impl<V> Default for SettingsAnswer<V> {
    /// Before a read's first answer.
    fn default() -> Self {
        Self { value: None, error: None }
    }
}

impl<V> SettingsAnswer<V> {
    /// Forget the failure of a read that has stopped.
    pub(crate) fn clear_failure(&mut self) {
        self.error = None;
    }

    /// The failure, or else the value, or none before the first answer.
    pub fn answer(&self) -> Option<Result<&V, &BridgeError>> {
        match &self.error {
            Some(error) => Some(Err(error)),
            None => self.value.as_ref().map(Ok),
        }
    }

    pub fn value(&self) -> Option<&V> {
        self.value.as_ref()
    }
}

impl<V: PartialEq> SettingsAnswer<V> {
    /// Take in a read's answer. A failure keeps the last value, and `on_failure` hears each
    /// failure that differs from the one before it.
    pub fn receive(
        &mut self,
        answer: Result<V, BridgeError>,
        on_failure: impl FnOnce(&BridgeError),
    ) -> Delivery {
        match answer {
            Ok(value) if self.value.as_ref() == Some(&value) && self.error.is_none() => {
                Delivery::Unchanged
            }
            Ok(value) => {
                self.value = Some(value);
                self.error = None;
                Delivery::Changed
            }
            Err(error) if self.error.as_ref() == Some(&error) => Delivery::Unchanged,
            Err(error) => {
                on_failure(&error);
                self.error = Some(error);
                Delivery::Changed
            }
        }
    }
}

/// One live read a settings screen shows: loading before its first answer, then the latest value,
/// or why the read failed. An answer equal to the state changes nothing. The next value replaces a
/// failure. `start` and `stop` run the read, and `retry` starts the running read again.
pub struct SettingsRead<V> {
    answer: SettingsAnswer<V>,
    /// How to start the read, while it runs.
    running: Option<Rc<dyn Fn() -> Arc<PulledValues<V>>>>,
    read: ScreenSubscription,
    unanswered: UnansweredCount,
    reporter: Arc<dyn BugReporter>,
    on_error: Rc<dyn Fn(BridgeError)>,
}

impl<V: PartialEq + 'static> SettingsRead<V> {
    /// `on_error` hears each failure that differs from the one before it, and each failed
    /// cancellation, and `reporter` a retry that no read can answer.
    pub fn new(
        unanswered: &UnansweredCount,
        reporter: Arc<dyn BugReporter>,
        on_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            answer: SettingsAnswer::default(),
            running: None,
            read: ScreenSubscription::default(),
            unanswered: unanswered.clone(),
            reporter,
            on_error: Rc::new(on_error),
        }
    }

    pub fn state(&self) -> SectionLoad<&V> {
        match self.answer.answer() {
            Some(Err(error)) => SectionLoad::Failed(error.clone()),
            Some(Ok(value)) => SectionLoad::Loaded(value),
            None => SectionLoad::Loading,
        }
    }

    /// The last value read, which a failure leaves for a caller that shows it beside the failure.
    pub fn value(&self) -> Option<&V> {
        self.answer.value()
    }

    /// Run the read `subscribe` starts until `stop`.
    pub fn start(
        &mut self,
        subscribe: impl Fn() -> Arc<PulledValues<V>> + 'static,
        cx: &Context<Self>,
    ) {
        let subscribe: Rc<dyn Fn() -> Arc<PulledValues<V>>> = Rc::new(subscribe);
        self.pull(subscribe.as_ref(), cx);
        self.running = Some(subscribe);
    }

    /// Stop the read, which keeps its last answer.
    pub fn stop(&mut self) -> SubscriptionEnd {
        self.running = None;
        self.read.stop()
    }

    /// Read again after a failure, while the read runs. A retry after the read stopped is a
    /// bug, which is reported and shown as the read's failure.
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        let Some(subscribe) = self.running.clone() else {
            let detail = "A retry of a settings read came after it stopped";
            report_bug(self.reporter.as_ref(), "Retry a settings read", detail, detail);
            let failure = BridgeError::diagnostic(BridgeErrorCategory::Internal, detail);
            if self.answer.receive(Err(failure), |_| {}) == Delivery::Changed {
                cx.notify();
            }
            return;
        };
        self.pull(subscribe.as_ref(), cx);
    }

    fn pull(&mut self, subscribe: &dyn Fn() -> Arc<PulledValues<V>>, cx: &Context<Self>) {
        let on_cancel = self.on_error.clone();
        self.read.start_filtered(
            subscribe(),
            &self.unanswered,
            cx,
            |state: &mut Self, answer| {
                state.answer.receive(answer, |error| (state.on_error)(error.clone()))
            },
            move |error| on_cancel(error),
        );
    }
}
