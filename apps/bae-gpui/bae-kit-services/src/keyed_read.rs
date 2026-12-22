use std::sync::Arc;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount};
use gpui::Context;

pub struct Shown<K, V> {
    pub key: K,
    pub value: V,
}

/// Replacing a keyed read retains its last answer while the new source opens.
pub struct KeyedRead<K, V> {
    key: Option<K>,
    shown: Option<Shown<K, V>>,
    read: ScreenSubscription,
}

impl<K, V> Default for KeyedRead<K, V> {
    fn default() -> Self {
        Self { key: None, shown: None, read: ScreenSubscription::default() }
    }
}

impl<K: Clone + PartialEq + 'static, V: 'static> KeyedRead<K, V> {
    pub fn shown(&self) -> Option<&Shown<K, V>> {
        self.shown.as_ref()
    }

    pub fn show<T: 'static>(
        &mut self,
        key: K,
        open: impl FnOnce(&K) -> Result<Arc<PulledValues<V>>, BridgeError>,
        count: &UnansweredCount,
        cx: &Context<T>,
        slot: impl Fn(&mut T) -> &mut Self + 'static,
        mut on_error: impl FnMut(&mut T, BridgeError) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) -> Result<(), BridgeError> {
        if self.key.as_ref() == Some(&key) && self.read.is_running() {
            return Ok(());
        }
        drop(self.stop());
        let source = open(&key)?;
        self.key = Some(key.clone());
        self.read.start(
            source,
            count,
            cx,
            move |owner, answer| match answer {
                Ok(value) => slot(owner).shown = Some(Shown { key: key.clone(), value }),
                Err(error) => on_error(owner, error),
            },
            on_cancel_error,
        );
        Ok(())
    }

    pub fn stop(&mut self) -> SubscriptionEnd {
        self.key = None;
        self.read.stop()
    }

    pub fn hide(&mut self) -> SubscriptionEnd {
        self.shown = None;
        self.stop()
    }
}
