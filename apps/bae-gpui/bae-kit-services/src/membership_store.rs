use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeError, BridgeMembersView, BridgeMembership};
use bae_gpui_bae_kit_store::{SubscriptionEnd, UnansweredCount};
use gpui::{App, Entity};

use crate::{settings_read::FollowedSettings, LibrarySettings, SettingsRead};

pub struct MembershipStore {
    members: FollowedSettings<BridgeMembership>,
    people: FollowedSettings<BridgeMembersView>,
}

impl MembershipStore {
    pub fn new(
        settings: &impl LibrarySettings,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> Self {
        let on_error: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let members = FollowedSettings::start(
            None,
            settings.subscribe_members(),
            unanswered,
            on_error.clone(),
            cx,
        );
        let people = FollowedSettings::start(
            None,
            settings.subscribe_members_view(),
            unanswered,
            on_error,
            cx,
        );
        Self { members, people }
    }

    pub fn members(&self) -> &Entity<SettingsRead<BridgeMembership>> {
        self.members.value()
    }

    pub fn people(&self) -> &Entity<SettingsRead<BridgeMembersView>> {
        self.people.value()
    }

    pub fn stop(&mut self) -> [SubscriptionEnd; 2] {
        [self.members.stop(), self.people.stop()]
    }
}
