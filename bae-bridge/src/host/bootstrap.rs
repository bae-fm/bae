use super::*;
use crate::types::*;
use bae_bridge_shared::BridgeCancellation;

/// The app's hold on a running join: cancel it before its request is sent,
/// or ask it to check for approval often while its waiting screen shows.
#[derive(uniffi::Object)]
pub struct BridgeJoinControl {
    control: bae_app_base::JoinControl,
}
#[uniffi::export]
impl BridgeJoinControl {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self { control: bae_app_base::JoinControl::new() })
    }
    pub fn cancel(&self) {
        self.control.cancel();
    }
    /// Whether the join's waiting screen shows. While it does, the join
    /// checks for approval every 5 seconds from the end of its last check;
    /// otherwise it checks on coven's doubling waits. A provider's cooldown
    /// holds either way.
    pub fn set_screen_shown(&self, shown: bool) {
        self.control.set_screen_shown(shown);
    }
}
impl BridgeHost {
    /// The restore codes saved for this person, on the caller's task.
    pub(super) async fn saved_restore_codes_now(
        &self,
    ) -> Result<Vec<coven::SavedRestoreEntry>, BridgeError> {
        bae_app_base::saved_restore_codes(&self.coven, &self.diagnostics)
            .await
            .map_err(|error| BridgeError::categorized(error.category(), &error))
    }

    /// Delete `store`'s saved restore code, on the caller's task.
    pub(super) async fn forget_saved_restore_code_now(
        &self,
        store: coven::StoreId,
    ) -> Result<(), BridgeError> {
        self.coven.forget_saved_restore_code(store).await.map_err(|error| {
            let error = coven::task::reported(&self.diagnostics, error);
            BridgeError::categorized(
                bae_diagnostics::bootstrap_category(&error),
                &bae_diagnostics::ByCause(&error),
            )
        })
    }
}

/// The joins and restores under way, each read on the caller's task.
impl BridgeHost {
    /// The unfinished setup to go on with, of the library `library` or, with
    /// `None`, of any.
    pub(crate) async fn unfinished_setup_of(
        &self,
        library: Option<coven::StoreId>,
    ) -> Result<Option<BridgeUnfinishedSetup>, BridgeError> {
        bae_app_base::unfinished_setup(&self.library_builder(), library, &self.diagnostics)
            .await
            .map(|setup| setup.map(BridgeUnfinishedSetup::from_core))
            .map_err(|error| BridgeError::categorized(error.category(), &error))
    }

    /// The join under way for the library `library`.
    pub(crate) async fn unfinished_join(
        &self,
        library: coven::StoreId,
    ) -> Result<Option<Arc<BridgeUnfinishedJoin>>, BridgeError> {
        bae_app_base::unfinished_join_for(&self.library_builder(), library, &self.diagnostics)
            .await
            .map(|join| join.map(|join| Arc::new(BridgeUnfinishedJoin { join })))
            .map_err(|error| BridgeError::categorized(error.category(), &error))
    }

    /// The result of an attempt whose library `setup` holds on this device.
    /// Coven answered that one does, so none is the bug `missing`, which goes
    /// to diagnostics.
    pub(crate) fn under_way(
        &self,
        setup: Option<BridgeUnfinishedSetup>,
        missing: &str,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        setup.map(|setup| BridgeBootstrapResult::UnderWay { setup }).ok_or_else(|| {
            let bug = bae_app_base::LibraryError::Internal(missing.to_string());
            self.diagnostics.report_bug("set up a library", &bug);
            bug.into()
        })
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl BridgeHost {
    pub async fn saved_restore_codes(
        self: Arc<Self>,
    ) -> Result<crate::BridgeSavedRestoreListing, BridgeError> {
        self.operations
            .clone()
            .run("BridgeHost.saved_restore_codes", move || async move {
                Ok(crate::BridgeSavedRestoreListing::from_core(
                    self.saved_restore_codes_now().await?,
                ))
            })
            .await
    }
    /// Delete the library's saved restore code, readable or not, and the S3
    /// key saved beside it: from iCloud Keychain on all the person's Apple
    /// devices, or from this phone's Block Store on Android. The library, its
    /// storage and every device's copy stay.
    pub async fn forget_saved_restore_code(
        self: Arc<Self>,
        library_id: String,
    ) -> Result<(), BridgeError> {
        let store = bae_bridge_shared::from_app::store(&library_id)?;
        self.operations
            .clone()
            .run("BridgeHost.forget_saved_restore_code", move || async move {
                self.forget_saved_restore_code_now(store).await
            })
            .await
    }
    pub async fn restore_from_code(
        self: Arc<Self>,
        code: String,
        credentials: Option<BridgeS3Credentials>,
        device_name: String,
        setup: Arc<crate::BridgeLibrarySetup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let (cancel, _cancel_on_drop) = cancellation.watched();
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.operations
            .clone()
            .run_to_completion(self.clone(), "restore library", move || async move {
                match bae_app_base::restore_from_code(
                    self.library_builder(),
                    &code,
                    credentials.map(BridgeS3Credentials::into_core),
                    &device_name,
                    |status| steps.bootstrap(status, true),
                    &cancel,
                    &self.diagnostics,
                )
                .await
                {
                    Ok(handle) => Ok(BridgeBootstrapResult::opened(handle, self)),
                    Err(error) => BridgeBootstrapResult::failure(error, self).await,
                }
            })
            .await
    }
    /// Restore a library this device holds with the person's current restore
    /// code, after another of their devices replaced their keys. The caller
    /// closed the library and showed the restore's warning before calling. A
    /// failed restore leaves the library on this device as it was, to open
    /// again or to retry. Called again, it finishes a restore that stopped
    /// partway. When this device already holds the code's keys, the call
    /// just opens the library, and that open's steps are written into
    /// `opening`'s stream.
    pub async fn restore_replacing_device(
        self: Arc<Self>,
        library_id: String,
        code: String,
        credentials: Option<BridgeS3Credentials>,
        device_name: String,
        setup: Arc<crate::BridgeLibrarySetup>,
        opening: Arc<crate::BridgeLibraryOpening>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let store = bae_bridge_shared::from_app::store(&library_id)?;
        let report = opening.report();
        let (cancel, _cancel_on_drop) = cancellation.watched();
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.operations
            .clone()
            .run_to_completion(
                self.clone(),
                "restore library over this device",
                move || async move {
                    self.closed(store).await?;
                    match bae_app_base::restore_replacing_device(
                        self.library_builder(),
                        store,
                        &code,
                        credentials.map(BridgeS3Credentials::into_core),
                        &device_name,
                        |status| steps.bootstrap(status, true),
                        report,
                        &cancel,
                        &self.diagnostics,
                    )
                    .await
                    {
                        Ok(handle) => Ok(BridgeBootstrapResult::opened(handle, self)),
                        Err(error) => BridgeBootstrapResult::failure(error, self).await,
                    }
                },
            )
            .await
    }
    pub async fn restore_from_saved_code(
        self: Arc<Self>,
        saved: Arc<BridgeSavedRestoreCode>,
        credentials: Option<BridgeS3Credentials>,
        device_name: String,
        setup: Arc<crate::BridgeLibrarySetup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let (cancel, _cancel_on_drop) = cancellation.watched();
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.operations
            .clone()
            .run_to_completion(self.clone(), "restore saved library", move || async move {
                match bae_app_base::restore_from_saved_code(
                    self.library_builder(),
                    &saved.saved,
                    credentials.map(BridgeS3Credentials::into_core),
                    &device_name,
                    |status| steps.bootstrap(status, true),
                    &cancel,
                    &self.diagnostics,
                )
                .await
                {
                    Ok(Some(handle)) => Ok(BridgeBootstrapResult::opened(handle, self)),
                    Ok(None) => Ok(BridgeBootstrapResult::SavedCodeRemoved),
                    Err(error) => BridgeBootstrapResult::failure(error, self).await,
                }
            })
            .await
    }
    /// Join a library from an invite as the person named `name`, which the
    /// join's request carries; the library's open asks for the person's
    /// profile under it. A blank `name` fails the call before anything is
    /// made.
    /// Dropping the call, as leaving the screen does, keeps the join for
    /// `resume_join` until it finds its approval; only `control.cancel()`
    /// cancels, and only before the request may have been sent. Once
    /// approved, the library opens even when its first load fails, as
    /// `Published` with the failure.
    pub async fn join_with_invite(
        self: Arc<Self>,
        code: String,
        name: String,
        device_name: String,
        setup: Arc<crate::BridgeLibrarySetup>,
        control: Arc<BridgeJoinControl>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let joiner = bae_bridge_shared::from_app::name(&name)?;
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.operations
            .clone()
            .run("BridgeHost.join_with_invite", move || async move {
                let store = bae_app_base::invited_library(&code)
                    .map_err(|error| BridgeError::categorized(error.category(), &error))?;
                let joined = bae_app_base::join_with_invite(
                    || self.library_builder(),
                    &code,
                    joiner,
                    &device_name,
                    self.clock.clone(),
                    |status| {
                        let cancellable = bae_app_base::join_cancellable(&status);
                        steps.bootstrap(status, cancellable)
                    },
                    &control.control,
                    self.local_network.clone(),
                    &self.diagnostics,
                )
                .await;
                BridgeBootstrapResult::joined(joined, store, self).await
            })
            .await
    }

    /// Add this device to the person's own library from a pairing code
    /// another of their devices shows. The call returns once that device
    /// approves; `Declined` says the pairing ended first. `credentials` are
    /// the S3 key the person typed for a code that carries none (the QR code
    /// carries it). Dropping the call or cancelling through `control` ends
    /// the pairing and removes this device's copy; the waiting screen sets
    /// `control.set_screen_shown` so the pairing checks every 5 seconds.
    pub async fn join_with_pairing(
        self: Arc<Self>,
        code: String,
        credentials: Option<BridgeS3Credentials>,
        device_name: String,
        setup: Arc<crate::BridgeLibrarySetup>,
        control: Arc<BridgeJoinControl>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.operations
            .clone()
            .run("BridgeHost.join_with_pairing", move || async move {
                let paired = bae_app_base::join_with_pairing(
                    self.library_builder(),
                    &code,
                    credentials.map(BridgeS3Credentials::into_core),
                    &device_name,
                    self.clock.clone(),
                    |status| {
                        let cancellable = bae_app_base::join_cancellable(&status);
                        steps.bootstrap(status, cancellable)
                    },
                    &control.control,
                    &self.diagnostics,
                )
                .await;
                BridgeBootstrapResult::paired(paired, self).await
            })
            .await
    }

    /// The unfinished setup for the app to go on with: a join first, or else a
    /// restore that stopped after it recorded itself. `library_id` names the
    /// library whose setup the app went on with before; `None` takes any
    /// library's, as bae starts. `None` when the device has no such setup.
    pub async fn unfinished_setup(
        self: Arc<Self>,
        library_id: Option<String>,
    ) -> Result<Option<crate::BridgeUnfinishedSetup>, BridgeError> {
        let library = library_id.as_deref().map(bae_bridge_shared::from_app::store).transpose()?;
        self.operations
            .clone()
            .run("BridgeHost.unfinished_setup", move || async move {
                self.unfinished_setup_of(library).await
            })
            .await
    }

    /// The join this device has under way for the library `library_id`, or
    /// `None` when it has none.
    pub async fn unfinished_join_for(
        self: Arc<Self>,
        library_id: String,
    ) -> Result<Option<Arc<BridgeUnfinishedJoin>>, BridgeError> {
        let library = bae_bridge_shared::from_app::store(&library_id)?;
        self.operations
            .clone()
            .run("BridgeHost.unfinished_join_for", move || async move {
                self.unfinished_join(library).await
            })
            .await
    }

    /// Delete the unfinished join or restore of `library_id` from this
    /// device, for one that can't resume: `unfinished_setup` and
    /// `unfinished_join_for` fail with `UnfinishedInstallationUnreadable`
    /// naming it until it is gone, so the app looks again afterwards. A join
    /// whose request was sent stays pending in the library's storage until its
    /// invite ends; the person's saved restore code stays. Fails as
    /// `Config` when this device has no such installation, or a call holds it.
    pub async fn discard_unfinished_installation(
        self: Arc<Self>,
        library_id: String,
    ) -> Result<(), BridgeError> {
        let store = bae_bridge_shared::from_app::store(&library_id)?;
        self.operations
            .clone()
            .run("BridgeHost.discard_unfinished_installation", move || async move {
                bae_app_base::discard_unfinished_installation(
                    &self.library_builder(),
                    store,
                    &self.diagnostics,
                )
                .await
                .map_err(|error| BridgeError::categorized(error.category(), &error))
            })
            .await
    }

    /// Continue a join from `unfinished_setup` or `unfinished_join_for` with
    /// the provider sign-in coven
    /// kept for it, signing in again only when coven asks for one. Dropping
    /// the call keeps the join, as for `join_with_invite`. While the computer
    /// that keeps the library does not answer, the join goes on trying, and
    /// `setup`'s state says so.
    pub async fn resume_join(
        self: Arc<Self>,
        join: Arc<BridgeUnfinishedJoin>,
        setup: Arc<crate::BridgeLibrarySetup>,
        control: Arc<BridgeJoinControl>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.operations
            .clone()
            .run("BridgeHost.resume_join", move || async move {
                let joined = bae_app_base::resume_join(
                    || self.library_builder(),
                    &join.join,
                    self.clock.clone(),
                    |status| {
                        let cancellable = bae_app_base::join_cancellable(&status);
                        steps.bootstrap(status, cancellable)
                    },
                    &control.control,
                    self.local_network.clone(),
                    &self.diagnostics,
                )
                .await;
                BridgeBootstrapResult::joined(joined, join.join.metadata.store_id, self).await
            })
            .await
    }

    /// Finish a restore from `unfinished_setup` with what core kept: no
    /// restore code, and a provider sign-in only when the kept one is gone or
    /// refused. `cancellation` ends it as it ends `restore_from_code`; once
    /// this device registered, the call fails as `RestoreRegistered` and the
    /// restore stays unfinished.
    pub async fn resume_restore(
        self: Arc<Self>,
        restore: Arc<BridgeUnfinishedRestore>,
        setup: Arc<crate::BridgeLibrarySetup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let (cancel, _cancel_on_drop) = cancellation.watched();
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.operations
            .clone()
            .run_to_completion(self.clone(), "finish restoring library", move || async move {
                match bae_app_base::resume_restore(
                    || self.library_builder(),
                    &restore.restore,
                    |status| steps.bootstrap(status, true),
                    &cancel,
                    &self.diagnostics,
                )
                .await
                {
                    Ok(handle) => Ok(BridgeBootstrapResult::opened(handle, self)),
                    Err(error) => BridgeBootstrapResult::failure(error, self).await,
                }
            })
            .await
    }

    /// The caller closes the active library and shows the reset warning before
    /// confirming. Confirming again finishes a reset that stopped partway,
    /// whose warning the person already saw.
    pub fn prepare_device_reset(
        self: Arc<Self>,
        library_id: String,
        device_name: String,
    ) -> Result<Arc<BridgeDeviceReset>, BridgeError> {
        Ok(Arc::new(BridgeDeviceReset {
            host: self,
            store: bae_bridge_shared::from_app::store(&library_id)?,
            device_name,
        }))
    }
}
#[derive(uniffi::Object)]
pub struct BridgeDeviceReset {
    host: Arc<BridgeHost>,
    store: coven::StoreId,
    device_name: String,
}
#[uniffi::export(async_runtime = "tokio")]
impl BridgeDeviceReset {
    /// Reset the device after the person accepted the warning: coven loads
    /// the library from storage again, telling `callback` how far it has
    /// come.
    /// Reset, writing where the reset stands into `setup`'s stream: the
    /// new installation's open, then each step of loading the library.
    pub async fn confirm(
        self: Arc<Self>,
        setup: Arc<crate::BridgeLibrarySetup>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.host
            .operations
            .clone()
            .run_to_completion(self.clone(), "reset device", move || async move {
                self.host.closed(self.store).await?;
                match bae_app_base::reset_device(
                    self.host.library_builder(),
                    self.store,
                    &self.device_name,
                    |status| steps.reset(status),
                    &self.host.diagnostics,
                )
                .await
                {
                    Ok(handle) => Ok(BridgeBootstrapResult::opened(handle, self.host.clone())),
                    Err(error) => BridgeBootstrapResult::failure(error, self.host.clone()).await,
                }
            })
            .await
    }

    /// `confirm` once the provider refused the Dropbox or OneDrive sign-in coven kept: sign in
    /// again to the provider of the library's location, then reset. `cancellation` stops only
    /// the sign-in, as dropping the call does: a reset under way goes on.
    pub async fn confirm_signed_in(
        self: Arc<Self>,
        setup: Arc<crate::BridgeLibrarySetup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeBootstrapResult, BridgeError> {
        let (cancel, _cancel_on_drop) = cancellation.watched();
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        self.host
            .operations
            .clone()
            .run_to_completion(self.clone(), "sign in again and reset device", move || async move {
                self.host.closed(self.store).await?;
                match bae_app_base::reset_device_signed_in(
                    &self.host.coven,
                    self.host.library_builder(),
                    self.store,
                    &self.device_name,
                    |status| steps.reset(status),
                    &cancel,
                    &self.host.diagnostics,
                )
                .await
                {
                    Ok(handle) => Ok(BridgeBootstrapResult::opened(handle, self.host.clone())),
                    Err(error) => BridgeBootstrapResult::failure(error, self.host.clone()).await,
                }
            })
            .await
    }
}

#[cfg(test)]
#[path = "bootstrap_tests.rs"]
mod tests;
