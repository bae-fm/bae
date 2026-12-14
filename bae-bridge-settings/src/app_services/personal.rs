use crate::SettingsServices;

impl SettingsServices {
    /// The person using this device, the other people, and how many people
    /// and devices the library has, now and after each change.
    pub fn subscribe_members_view(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeMembersView> {
        let query = crate::reads::members::subscribe_members_view(self.library.store());
        self.library.manager().values_until_closed(query)
    }
    /// The person with member id `member`, now and after each change.
    pub fn subscribe_member(
        &self,
        member: coven::MemberId,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeLibraryMember>> {
        let query = crate::reads::members::subscribe_member(self.library.store(), member);
        self.library.manager().values_until_closed(query)
    }
    /// How the library shows ratings, now and after each change.
    pub fn subscribe_rating_systems(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_members::profiles::RatingSystemsSettings> {
        self.library
            .manager()
            .values_until_closed(self.library.profiles().subscribe_rating_systems())
    }
}
