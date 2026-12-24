use std::sync::Arc;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{
    Delivery, PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, AppContext, Context, Entity};

use crate::playback_store::write;

#[derive(PartialEq)]
pub struct Shown<K, V> {
    pub key: K,
    pub value: V,
}

/// Replacing a keyed read retains its last answer while the new source opens.
pub struct KeyedRead<K, V> {
    key: Option<K>,
    shown: Entity<Option<Shown<K, V>>>,
    /// Why the last answer was a failure, with the key it was read by, until the read answers
    /// again.
    error: Entity<Option<Shown<K, BridgeError>>>,
    read: ScreenSubscription,
}

impl<K: Clone + PartialEq + 'static, V: PartialEq + 'static> KeyedRead<K, V> {
    pub fn new(cx: &mut App) -> Self {
        Self {
            key: None,
            shown: cx.new(|_| None),
            error: cx.new(|_| None),
            read: ScreenSubscription::default(),
        }
    }

    /// The last answer with the key it was read by, notified when either changes.
    pub fn shown(&self) -> &Entity<Option<Shown<K, V>>> {
        &self.shown
    }

    /// Why the read couldn't be done, notified when that changes: `shown` keeps what it last
    /// answered beside it.
    pub fn error(&self) -> &Entity<Option<Shown<K, BridgeError>>> {
        &self.error
    }

    /// Shows that the read of `key` failed, until it answers or is hidden.
    pub(crate) fn fail(&self, key: K, error: BridgeError, cx: &mut App) {
        write(&self.error, Some(Shown { key, value: error }), cx);
    }

    pub fn show<T: 'static>(
        &mut self,
        key: K,
        open: impl FnOnce(&K) -> Result<Arc<PulledValues<V>>, BridgeError>,
        count: &UnansweredCount,
        cx: &Context<T>,
        slot: impl Fn(&mut T) -> &mut Self + 'static,
        mut on_error: impl FnMut(&mut T, BridgeError, &mut Context<T>) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) -> Result<(), BridgeError> {
        if self.key.as_ref() == Some(&key) && self.read.is_running() {
            return Ok(());
        }
        drop(self.stop());
        // A read that cannot start keeps its key, so that a retry asks for it again.
        self.key = Some(key.clone());
        let source = open(&key)?;
        self.read.start_with_context(
            source,
            count,
            cx,
            move |owner, answer, cx| {
                match answer {
                    Ok(value) => {
                        let shown = Shown { key: key.clone(), value };
                        let read = slot(owner);
                        write(&read.shown, Some(shown), cx);
                        write(&read.error, None, cx);
                    }
                    Err(error) => {
                        slot(owner).fail(key.clone(), error.clone(), cx);
                        on_error(owner, error, cx);
                    }
                }
                // The answer is an entity of its own, which tells its own observers.
                Delivery::Unchanged
            },
            |_| {},
            on_cancel_error,
        );
        Ok(())
    }

    /// The key asked for and not stopped since.
    pub(crate) fn key(&self) -> Option<&K> {
        self.key.as_ref()
    }

    /// The key asked for and not stopped since, forgotten so that the next `show` of it reads
    /// again.
    pub fn take_key(&mut self) -> Option<K> {
        self.key.take()
    }

    pub fn stop(&mut self) -> SubscriptionEnd {
        self.key = None;
        self.read.stop()
    }

    /// Stop the read and forget what it read.
    pub fn hide(&mut self, cx: &mut App) -> SubscriptionEnd {
        write(&self.shown, None, cx);
        write(&self.error, None, cx);
        self.stop()
    }
}
