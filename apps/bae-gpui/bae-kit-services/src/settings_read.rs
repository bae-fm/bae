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
                move |state: &mut SettingsRead<V>, answer| match answer {
                    Ok(value) if state.value.as_ref() == Some(&value) && state.error.is_none() => {
                        Delivery::Unchanged
                    }
                    Ok(value) => {
                        state.value = Some(value);
                        state.error = None;
                        Delivery::Changed
                    }
                    Err(error) if state.error.as_ref() == Some(&error) => Delivery::Unchanged,
                    Err(error) => {
                        on_error(error.clone());
                        state.error = Some(error);
                        Delivery::Changed
                    }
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
