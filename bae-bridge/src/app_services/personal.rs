use super::*;
use bae_members::collections::{CollectionError, RatingTarget, Stars};

impl AppServices {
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

impl AppServices {
    /// History's reads under `filter`: everyone's plays, or one person's.
    pub fn history_list(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> crate::lists::ListReads {
        super::list_reads::list_reads(
            self,
            move |services, window| services.subscribe_history_window(filter, window),
            move |services, key| services.subscribe_history_position(filter, key),
            move |services, position| async move {
                services.library.views().history_key_at(filter, position).await
            },
        )
    }

    /// One window of History's plays under `filter`, newest first.
    pub fn subscribe_history_window(
        &self,
        filter: bae_views::history::HistoryFilter,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        super::list_reads::list_window(
            self.library.manager(),
            self.library.views().subscribe_history_window(filter, window),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::History),
        )
    }

    /// How many plays History shows under `filter`, with its menu of whose
    /// plays.
    pub fn subscribe_history_count(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        self.library.manager().values_until_closed(
            self.library
                .views()
                .subscribe_history_count(filter)
                .process(|count| Ok(crate::lists::resolve_history_count(count))),
        )
    }

    /// How many plays History shows under `filter` before the row at `key`.
    pub fn subscribe_history_position(
        &self,
        filter: bae_views::history::HistoryFilter,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        super::list_reads::list_position(
            self.library.manager(),
            self.library.views().subscribe_history_position(filter, key),
        )
    }
}
