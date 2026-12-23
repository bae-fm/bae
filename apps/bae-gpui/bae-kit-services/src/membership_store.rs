use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeMembersView, BridgeMembership};
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues, SubscriptionEnd, UnansweredCount};
use gpui::{App, AppContext, Entity};

use crate::{LibrarySettings, SettingsRead};

pub struct MembershipStore {
    members: Entity<SettingsRead<BridgeMembership>>,
    people: Entity<SettingsRead<BridgeMembersView>>,
}

impl MembershipStore {
    pub fn new(
        settings: Arc<impl LibrarySettings>,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> Self {
        let on_error: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let members = cx.new(|cx| {
            let on_error = on_error.clone();
            let mut read = SettingsRead::new(unanswered, move |error| on_error(error));
            let settings = settings.clone();
            read.start(move || settings.subscribe_members(), cx);
            read
        });
        let people = cx.new(|cx| {
            let mut read = SettingsRead::new(unanswered, move |error| on_error(error));
            read.start(
                move || {
                    let source = settings.subscribe_members_view();
                    let cancel = source.clone();
                    PulledValues::new(
                        move || source.clone().next(),
                        move || cancel.clone().cancel(),
                    )
                },
                cx,
            );
            read
        });
        Self { members, people }
    }

    pub fn members(&self) -> &Entity<SettingsRead<BridgeMembership>> {
        &self.members
    }

    pub fn people(&self) -> &Entity<SettingsRead<BridgeMembersView>> {
        &self.people
    }

    pub fn stop(&mut self, cx: &mut App) -> [SubscriptionEnd; 2] {
        [
            self.members.update(cx, |read, _| read.stop()),
            self.people.update(cx, |read, _| read.stop()),
        ]
    }
}
