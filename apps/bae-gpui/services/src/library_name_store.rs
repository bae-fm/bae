use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeSettings};
use bae_gpui_bae_kit_services::SettingsAnswer;
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount};
use gpui::Context;

/// The calls [`LibraryNameStore`] makes on the library's settings.
pub trait LibraryNameCalls: Send + Sync + 'static {
    fn subscribe_library_name(&self) -> Arc<PulledValues<String>>;
    fn library_name(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static;
}

impl LibraryNameCalls for BridgeSettings {
    fn subscribe_library_name(&self) -> Arc<PulledValues<String>> {
        let read = BridgeSettings::subscribe_library_name(self);
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    async fn library_name(self: Arc<Self>) -> Result<String, BridgeError> {
        BridgeSettings::library_name(self).await
    }
}

/// One screen following the library's name, which [`LibraryNameStore::suspend`] ends.
#[must_use]
pub struct LibraryNameFollower(());

/// The library's name, read while a screen follows it. An editor of the name starts from
/// [`Self::current`], the name as it stands.
pub struct LibraryNameStore<C: LibraryNameCalls> {
    calls: Arc<C>,
    name: SettingsAnswer<String>,
    /// How many screens follow the name now.
    followers: usize,
    read: ScreenSubscription,
}

impl<C: LibraryNameCalls> LibraryNameStore<C> {
    pub fn new(calls: Arc<C>) -> Self {
        Self {
            calls,
            name: SettingsAnswer::default(),
            followers: 0,
            read: ScreenSubscription::default(),
        }
    }

    /// The name the screens following it show, or none before its first value and once no screen
    /// follows it.
    pub fn name(&self) -> Option<&str> {
        self.name.value().map(String::as_str)
    }

    pub fn read_error(&self) -> Option<&BridgeError> {
        self.name.answer().and_then(Result::err)
    }

    /// Follow the name until the screen gives the follower back to [`Self::suspend`].
    pub fn follow(
        &mut self,
        count: &UnansweredCount,
        on_end_error: impl FnOnce(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> LibraryNameFollower {
        self.followers += 1;
        if self.read.is_running() {
            return LibraryNameFollower(());
        }
        self.read.start_filtered(
            self.calls.subscribe_library_name(),
            count,
            cx,
            |store, answer| {
                store.name.receive(answer, |error| {
                    tracing::error!(?error, "Could not read the library name")
                })
            },
            on_end_error,
        );
        LibraryNameFollower(())
    }

    /// One screen stops following the name. The last one ends the read, whose end this returns.
    pub fn suspend(
        &mut self,
        _follower: LibraryNameFollower,
        cx: &mut Context<Self>,
    ) -> Option<SubscriptionEnd> {
        self.followers -= 1;
        if self.followers > 0 {
            return None;
        }
        self.name = SettingsAnswer::default();
        cx.notify();
        Some(self.read.stop())
    }

    /// The name as it stands now, for an editor that starts from it.
    pub fn current(
        &self,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static + use<C> {
        self.calls.clone().library_name()
    }
}
