use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    BridgeError, BridgeRatedItems, BridgeRatingSystem, BridgeRatingSystems, BridgeSettings,
};
use bae_gpui_bae_kit_services::SettingsAnswer;
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount};
use gpui::{App, Context};

pub trait RatingSystemsCalls: Send + Sync + 'static {
    fn subscribe_rating_systems(&self) -> Arc<PulledValues<BridgeRatingSystems>>;
    fn set_rating_system(
        self: Arc<Self>,
        items: BridgeRatedItems,
        system: BridgeRatingSystem,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

impl RatingSystemsCalls for BridgeSettings {
    fn subscribe_rating_systems(&self) -> Arc<PulledValues<BridgeRatingSystems>> {
        let read = BridgeSettings::subscribe_rating_systems(self);
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    async fn set_rating_system(
        self: Arc<Self>,
        items: BridgeRatedItems,
        system: BridgeRatingSystem,
    ) -> Result<(), BridgeError> {
        BridgeSettings::set_rating_system(self, items, system).await
    }
}

#[derive(Default)]
pub struct RatingSystemsStore {
    systems: SettingsAnswer<BridgeRatingSystems>,
    pending: [Option<BridgeRatingSystem>; 2],
    read: ScreenSubscription,
}

impl RatingSystemsStore {
    pub fn systems(&self) -> Option<BridgeRatingSystems> {
        self.systems.value().copied()
    }

    pub fn read_error(&self) -> Option<&BridgeError> {
        self.systems.answer().and_then(Result::err)
    }

    pub fn pending(&self, items: BridgeRatedItems) -> Option<BridgeRatingSystem> {
        self.pending[slot(items)]
    }

    pub fn follow(
        &mut self,
        calls: &impl RatingSystemsCalls,
        count: &UnansweredCount,
        on_end_error: impl FnOnce(BridgeError) + 'static,
        cx: &Context<Self>,
    ) {
        if self.read.is_running() {
            return;
        }
        self.read.start_filtered(
            calls.subscribe_rating_systems(),
            count,
            cx,
            |store, answer| {
                store.systems.receive(answer, |error| {
                    tracing::error!(?error, "Could not read the rating systems")
                })
            },
            on_end_error,
        );
    }

    /// Stop following the systems, which forgets what was read: the next screen starts from its
    /// own read. A choice still being written stays.
    pub fn suspend(&mut self, cx: &mut Context<Self>) -> SubscriptionEnd {
        self.systems = SettingsAnswer::default();
        cx.notify();
        self.read.stop()
    }

    /// Show `items` with `system`. A choice for `items` waits out an earlier one for the same
    /// items. `on_error` hears a failed write, also after the screen has stopped following.
    pub fn choose(
        &mut self,
        items: BridgeRatedItems,
        system: BridgeRatingSystem,
        calls: Arc<impl RatingSystemsCalls>,
        count: &UnansweredCount,
        on_error: impl FnOnce(BridgeError, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        let slot = slot(items);
        if self.pending[slot].is_some() {
            return;
        }
        self.pending[slot] = Some(system);
        let mut command = count.command();
        cx.spawn(async move |owner, cx| {
            if let Err(error) = command.run(calls.set_rating_system(items, system)).await {
                cx.update(|cx| on_error(error, cx));
            }
            owner.update_unless_released(cx, |store, cx| {
                store.pending[slot] = None;
                cx.notify();
            });
            drop(command);
        })
        .detach();
        cx.notify();
    }
}

fn slot(items: BridgeRatedItems) -> usize {
    match items {
        BridgeRatedItems::Albums => 0,
        BridgeRatedItems::Tracks => 1,
    }
}
