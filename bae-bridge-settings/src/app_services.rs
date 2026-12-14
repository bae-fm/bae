//! The settings area's calls on the open library, and in the desktop apps on
//! the servers over it.

#[cfg(desktop)]
use std::sync::Arc;

mod personal;

/// Why switching a metadata source on or off failed: the preference was
/// refused or could not be written, or the searches asking the source could
/// not be closed after it was.
#[derive(Debug, thiserror::Error)]
pub enum MetadataSourceSwitchError {
    #[error(transparent)]
    Preference(#[from] bae_preferences::PreferencesError),
    #[error(transparent)]
    Searches(#[from] bae_app_base::LibraryError),
}

/// The formats a save panel's menu lists, read live, with the one its pop-up
/// shows chosen: the format the person selected while a row holds it, else
/// the format the last save used. The selection changes in place through
/// [`bae_store::live_query::LiveRead::set`].
pub type LiveSaveChoice =
    bae_store::live_query::LiveRead<String, Vec<crate::types::BridgeSaveChoiceRow>>;

#[derive(Clone)]
pub struct SettingsServices {
    pub(crate) library: bae_app_base::OpenLibrary,
    /// The servers over the library, whose settings and status the desktop's
    /// settings screens set and watch.
    #[cfg(desktop)]
    pub(crate) servers: Arc<bae_app_desktop::DesktopServices>,
}

impl SettingsServices {
    /// The settings services over the library `desktop` has open and the
    /// servers it runs.
    #[cfg(desktop)]
    pub fn new(desktop: &bae_app_desktop::DesktopLibrary) -> Self {
        Self { library: desktop.library().clone(), servers: desktop.servers().clone() }
    }

    /// The settings services over `library`. A phone runs no servers.
    #[cfg(not(desktop))]
    pub fn new(library: &bae_app_base::OpenLibrary) -> Self {
        Self { library: library.clone() }
    }

    /// The library's preferences as stored now, as the settings screens read
    /// them.
    pub async fn config(&self) -> Result<crate::types::BridgeConfig, bae_store::DbError> {
        let manager = self.library.manager();
        crate::reads::preferences::config(self.library.store(), &manager.library_path()).await
    }

    /// The library's preferences as the settings screens read them: the
    /// first value at once, then one after each write that changes them.
    pub fn subscribe_config(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeConfig> {
        let manager = self.library.manager();
        manager.values_until_closed(crate::reads::preferences::subscribe_config(
            self.library.store(),
            &manager.library_path(),
        ))
    }

    /// How this device saves as stored now.
    pub async fn saving(&self) -> Result<crate::types::BridgeSaving, bae_store::DbError> {
        crate::reads::saving::saving(self.library.store()).await
    }

    /// How this device saves: the first value at once, then one after each
    /// change.
    pub fn subscribe_saving(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeSaving> {
        self.library
            .manager()
            .values_until_closed(crate::reads::saving::subscribe_saving(self.library.store()))
    }

    /// The storage the library records for this device and person, as stored
    /// now.
    pub async fn recorded_storage(
        &self,
    ) -> Result<crate::types::BridgeRecordedStorage, bae_store::DbError> {
        crate::reads::recorded_storage::recorded_storage(self.library.store()).await
    }

    /// The recorded storage: the first value at once, then one after each
    /// change.
    pub fn subscribe_recorded_storage(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeRecordedStorage> {
        self.library.manager().values_until_closed(
            crate::reads::recorded_storage::subscribe_recorded_storage(self.library.store()),
        )
    }

    /// The save formats in menu order, with the one a save panel shows for
    /// the format `selected` chosen: that format while a row holds it, else
    /// the one the last save used. To select another format, set it on the
    /// same read.
    pub fn subscribe_save_choice(&self, selected: String) -> LiveSaveChoice {
        LiveSaveChoice::new(
            self.library.manager().until_closed(crate::reads::saving::subscribe_save_choice(
                self.library.store(),
                selected,
            )),
            |_read, choice| Some(choice),
        )
    }

    /// The save preset `id`, which the format editor reads live: none once no
    /// preset has the id.
    pub fn subscribe_save_preset(
        &self,
        id: String,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeSavePreset>> {
        self.library.manager().values_until_closed(crate::reads::saving::subscribe_save_preset(
            self.library.store(),
            id,
        ))
    }

    /// Ask, or stop asking, one metadata source — the switch on the Find online
    /// header and in Settings, which are two views of this one preference.
    ///
    /// Written here rather than delegated, because switching a source off is
    /// not only a preference: everything already asking it has to stop, which
    /// import does once the preference is written.
    pub async fn set_metadata_source_enabled(
        &self,
        source: bae_catalogs::catalog::LookupCatalog,
        enabled: bool,
    ) -> Result<(), MetadataSourceSwitchError> {
        self.library.preferences().set_metadata_source_enabled(source, enabled).await?;
        #[cfg(desktop)]
        if !enabled {
            bae_import::stop_asking_metadata_source(
                self.library.import(),
                self.library.identification(),
                source,
            )
            .await
            .map_err(bae_app_base::LibraryError::from)?;
        }
        Ok(())
    }

    pub fn subscribe_device_storage(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_app_base::DeviceStorage> {
        self.library
            .manager()
            .values_until_closed(self.library.manager().subscribe_device_storage())
    }

    pub fn subscribe_members(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeMembership> {
        let query = crate::reads::members::subscribe_members(self.library.store());
        self.library.manager().values_until_closed(query)
    }

    pub fn follow_add_device(
        &self,
        pairing: coven::AddDeviceId,
    ) -> bae_store::live_query::LiveValues<Option<coven::AddDeviceStatus>> {
        self.library
            .manager()
            .values_until_closed(self.library.membership().follow_add_device(pairing))
    }

    pub(crate) fn subscribe_admin_changes(
        &self,
        request: crate::reads::admin_changes::AdminChangesRequest,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeAdminChanges> {
        let query = request.subscribe(self.library.store());
        self.library.manager().values_until_closed(query)
    }

    /// This device's open invites, each with the pending record of its
    /// operation when coven holds one.
    pub fn subscribe_invites(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgeInviteEntry>> {
        let query = crate::reads::invites::subscribe_invites(self.library.store());
        self.library.manager().values_until_closed(query)
    }

    /// The open invite `invite`, live: none once it has ended.
    pub fn subscribe_invite(
        &self,
        invite: coven::InviteId,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeInvite>> {
        let query = crate::reads::invites::subscribe_invite(self.library.store(), invite);
        self.library.manager().values_until_closed(query)
    }

    /// The first of this device's open invites whose join request waits for
    /// the admin's decision, other than those in `closed`, live.
    pub fn subscribe_waiting_join_request(
        &self,
        closed: Vec<coven::InviteId>,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeInvite>> {
        let query = crate::reads::invites::subscribe_waiting_request(self.library.store(), closed);
        self.library.manager().values_until_closed(query)
    }

    /// Cancel an invite and take back its access. Once approval of its
    /// person has begun, the invite can't be cancelled (§5.6).
    pub async fn cancel_invite(
        &self,
        invite: &coven::InviteId,
    ) -> Result<(), bae_app_base::LibraryError> {
        match self.library.membership().cancel_invite(invite).await {
            Err(error @ coven::SyncError::InvitationChanged) => {
                Err(bae_app_base::LibraryError::InviteJoining(error))
            }
            result => Ok(result?),
        }
    }

    pub fn subscribe_library_name(&self) -> bae_store::live_query::LiveValues<String> {
        self.library.manager().values_until_closed(self.library.store().subscribe_store_name())
    }

    /// Set how playback evens out loudness on this device. The setting is
    /// written first, then playback applies it at once to the track playing
    /// and the one staged after it.
    pub async fn set_replay_gain_mode(
        &self,
        mode: bae_preferences::ReplayGainMode,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.library.preferences().set_replay_gain_mode(mode).await?;
        self.library.playback().set_replay_gain_mode(mode);
        Ok(())
    }

    /// Set whether playback pauses between vinyl/cassette sides and CD discs. Turning it on
    /// must take effect at the boundary already staged for gapless playback,
    /// not just the next one: `preload_next_track` decides staging once, at
    /// preload time, so writing the config alone leaves an already-staged
    /// track to cross gaplessly. Turning it off needs no follow-up — the
    /// drain-time gate (`side_pause_for_queue_front`) already re-reads the
    /// config before every boundary.
    pub async fn set_pause_between_sides(
        &self,
        enabled: bool,
    ) -> Result<(), bae_preferences::PreferencesError> {
        self.library.preferences().set_pause_between_sides(enabled).await?;
        if enabled {
            self.library.playback().reevaluate_side_pause_staging();
        }
        Ok(())
    }
}
