use crate::SettingsServices;
use bae_members::collections::{CollectionError, RatingTarget, Stars};

impl SettingsServices {
    delegate_async!(profiles, rename_profile => rename_profile(name: &str) -> Result<(), bae_members::profiles::ProfileError>);
    delegate_async!(profiles, set_history_sharing => set_history_sharing(sharing: bae_members::profiles::HistorySharing) -> Result<(), bae_members::profiles::ProfileError>);

    /// Set this person's avatar to the image in `bytes`, or clear it with
    /// `None`.
    pub async fn set_avatar(
        &self,
        bytes: Option<Vec<u8>>,
    ) -> Result<(), bae_members::profiles::AvatarError> {
        self.library.profiles().set_avatar_image(self.library.diagnostics(), bytes).await
    }
    delegate_async!(profiles, avatar => avatar(member: coven::MemberId) -> Result<Option<Vec<u8>>, bae_members::profiles::ProfileError>);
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
    delegate_async!(profiles, set_rating => set_rating(target: RatingTarget, stars: Option<Stars>) -> Result<(), CollectionError>);
    delegate_async!(profiles, set_hearted => set_hearted(target: RatingTarget, hearted: bool) -> Result<(), CollectionError>);
    delegate_async!(profiles, set_library_languages => set_library_languages(languages: Vec<String>) -> Result<(), bae_members::profiles::LibraryLanguageError>);
    delegate_async!(profiles, set_rating_system => set_rating_system(items: bae_members::profiles::RatedItems, system: bae_members::profiles::RatingSystem) -> Result<(), bae_members::profiles::RatingSystemError>);
    /// How the library shows ratings, now and after each change.
    pub fn subscribe_rating_systems(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_members::profiles::RatingSystemsSettings> {
        self.library
            .manager()
            .values_until_closed(self.library.profiles().subscribe_rating_systems())
    }
}
