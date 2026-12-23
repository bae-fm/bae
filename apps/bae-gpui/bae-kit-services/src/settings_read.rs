use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{
    Delivery, PulledSubscription, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, AppContext, Entity};

/// The latest result and the last value that core confirmed.
pub struct SettingsRead<V> {
    value: Option<V>,
    error: Option<BridgeError>,
}

impl<V> SettingsRead<V> {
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

impl<V> Default for SettingsRead<V> {
    /// Before a read's first answer.
    fn default() -> Self {
        Self { value: None, error: None }
    }
}

impl<V: PartialEq> SettingsRead<V> {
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

pub(crate) struct FollowedSettings<V> {
    value: Entity<SettingsRead<V>>,
    read: ScreenSubscription,
}

impl<V: PartialEq + 'static> FollowedSettings<V> {
    pub(crate) fn start(
        seed: Option<V>,
        source: Arc<impl PulledSubscription<Value = V>>,
        unanswered: &UnansweredCount,
        on_error: Rc<dyn Fn(BridgeError)>,
        cx: &mut App,
    ) -> Self {
        let mut read = ScreenSubscription::default();
        let value = cx.new(|cx| {
            let on_cancel = on_error.clone();
            read.start_filtered(
                source,
                unanswered,
                cx,
                move |state: &mut SettingsRead<V>, answer| {
                    state.receive(answer, |error| on_error(error.clone()))
                },
                move |error| on_cancel(error),
            );
            SettingsRead { value: seed, error: None }
        });
        Self { value, read }
    }

    pub(crate) fn value(&self) -> &Entity<SettingsRead<V>> {
        &self.value
    }

    pub(crate) fn stop(&mut self) -> SubscriptionEnd {
        self.read.stop()
    }
}
