//! Making this device's copy of a library: creating a library, restoring
//! one from a restore code, joining one from an invite, and resetting or
//! replacing this device's copy.
//!
//! Each function here awaits coven's calls on this device's installation, so
//! it reports a bug one carries back to the `diagnostics` it is handed, as
//! the store reports its own calls'.

mod auth;
mod waiting;

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::configure_store;
use tokio::sync::watch;

#[derive(Debug, thiserror::Error)]
pub enum RestoreFromCodeError {
    #[error("restore cancelled")]
    Cancelled,
    #[error("restore failed: {0}")]
    Restore(#[source] Box<coven::BootstrapError>),
}

impl TypedError for RestoreFromCodeError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, RestoreFromCodeError { Cancelled, Restore }));
        match self {
            Self::Restore(error) => fields.cause(error.as_ref()),
            Self::Cancelled => {}
        }
    }
}

impl RestoreFromCodeError {
    /// What the person can do about the failure: fix the code, the cloud
    /// credentials, or the keyring, or retry once the cloud is reachable.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Cancelled => bae_diagnostics::UiErrorCategory::Internal,
            Self::Restore(error) => bae_diagnostics::bootstrap_category(error),
        }
    }
}

/// Where a setup call stands: signing in to a provider, which bae runs before
/// coven's call, or the step coven runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapStatus {
    /// Waiting for the person to sign in on `provider`'s page.
    SigningIn {
        provider: coven::CloudProvider,
    },
    Coven(coven::BootstrapStatus),
    /// The join's request is sent and the computer that keeps the library does
    /// not answer. bae goes on trying it; this is the step to go on showing.
    Unanswered(coven::BootstrapStatus),
}

impl From<coven::BootstrapStatus> for BootstrapStatus {
    fn from(status: coven::BootstrapStatus) -> Self {
        Self::Coven(status)
    }
}

/// `builder` with its file transfers limited as `limits` says, per direction.
pub(crate) fn with_transfer_limits(
    builder: coven::CovenBuilder,
    limits: coven::TransferLimits,
) -> coven::CovenBuilder {
    builder.max_concurrent_uploads(limits.uploads).max_concurrent_downloads(limits.downloads)
}

/// `builder` configured as bae's store for loading a library from storage,
/// under the default transfer limits: the library's own preferences are in
/// the store being loaded, so they apply once it opens.
fn loading_builder(builder: coven::CovenBuilder) -> coven::CovenBuilder {
    with_transfer_limits(
        configure_store(builder, crate::SCHEMA),
        bae_app_dir::default_transfer_limits(),
    )
}

/// Create a store named `name`, registering this device as `device_name`, with
/// its creator, `creator`, as its first member: coven records their name and
/// their private circle in the store's first slot, and the joining write
/// gives them their profile as that slot applies, as a joiner's device gives
/// a joiner theirs (§5.4). The schema's first write then writes the rows
/// every library starts with, such as its rating systems, before the store
/// is visible. Retains the store's open handle, including its identity
/// custody.
pub async fn create_library(
    builder: coven::CovenBuilder,
    name: bae_store::EnteredName,
    creator: bae_store::EnteredName,
    device_name: &str,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, coven::StoreCreationError> {
    configure_store(builder, crate::SCHEMA)
        .create_store(
            name.as_str(),
            device_name,
            creator.as_str(),
            |member| bae_members::profiles::private_circle_name(&member),
            &[],
            crate::SCHEMA.first_write(),
        )
        .await
        .map_err(|error| coven::task::reported(diagnostics, error))
}

/// Restore with a separately entered S3 key and coven's own OAuth presentation.
/// The returned handle retains session custody; the caller keeps it for the
/// running library instead of reopening from a second configuration copy.
pub async fn restore_from_code(
    mut builder: coven::CovenBuilder,
    code: &str,
    s3_credentials: Option<coven::S3Credentials>,
    device_name: &str,
    on_status: impl Fn(BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, RestoreFromCodeError> {
    let code = &bae_members::membership::entered(code);
    let metadata = auth::code_metadata(code)?;
    auth::authenticate(&mut builder, metadata.oauth_access, &on_status, cancel, diagnostics)
        .await?;
    coven::restore_from_code(
        loading_builder(builder),
        code,
        s3_credentials,
        device_name,
        move |status| on_status(status.into()),
        cancel,
    )
    .await
    .map_err(|error| reported_restore_error(diagnostics, error))
}

pub async fn restore_from_saved_code(
    mut builder: coven::CovenBuilder,
    saved: &coven::SavedRestoreCode,
    s3_credentials: Option<coven::S3Credentials>,
    device_name: &str,
    on_status: impl Fn(BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<coven::CovenHandle>, RestoreFromCodeError> {
    let access = saved.location.oauth_access();
    auth::authenticate(&mut builder, access, &on_status, cancel, diagnostics).await?;
    coven::restore_from_saved_code(
        loading_builder(builder),
        saved,
        s3_credentials,
        device_name,
        move |status| on_status(status.into()),
        cancel,
    )
    .await
    .map_err(|error| reported_restore_error(diagnostics, error))
}

/// A join that let this device in: the library's open handle, and what
/// failed once coven published it, if anything. The person's profile is
/// written as their device registers, which coven's load of the library
/// applies (§5.4).
pub enum JoinedLibrary {
    /// The library loaded.
    Loaded(coven::CovenHandle),
    /// The library is open, and `failure` failed once coven had published
    /// it: its first load (lost storage access among the causes), or
    /// keeping the published library. Its sync goes on from where the load
    /// stopped; its sync state shows a load that can't reach storage (§5.6).
    Published { handle: coven::CovenHandle, failure: Box<coven::BootstrapError> },
}

/// The app's hold on a running join: cancel it before its request is sent, or
/// check for approval often while the waiting screen shows. One control
/// covers coven's join and any provider sign-in bae runs for it.
pub struct JoinControl {
    sign_in: watch::Sender<bool>,
    join: coven::JoinControl,
    /// The hold on coven's checks while the waiting screen shows.
    often: std::sync::Mutex<Option<coven::SyncOftenGuard>>,
}

impl JoinControl {
    pub fn new() -> Self {
        Self {
            sign_in: watch::channel(false).0,
            join: coven::JoinControl::new(),
            often: std::sync::Mutex::new(None),
        }
    }

    /// Cancel the join. Once its request may have been sent, coven keeps the
    /// join and the call ends with `BootstrapError::JoinRequestSent`; once
    /// the join has found its approval, the cancel changes nothing, and the
    /// call opens the library.
    pub fn cancel(&self) {
        self.sign_in.send_replace(true);
        self.join.cancel();
    }

    /// Whether the join's waiting screen shows. While it does, the join
    /// checks for approval every `bae_members::membership::WAITING_SCREEN_CHECK_INTERVAL` from the
    /// end of its last check, and otherwise on coven's doubling waits.
    pub fn set_screen_shown(&self, shown: bool) {
        let mut often = self.often.lock().expect("the check hold's lock is never poisoned");
        match (shown, often.is_some()) {
            (true, false) => {
                *often = Some(
                    self.join.check_often(bae_members::membership::WAITING_SCREEN_CHECK_INTERVAL),
                )
            }
            (false, true) => *often = None,
            (true, true) | (false, false) => {}
        }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl JoinControl {
    /// A control whose join checks for approval every
    /// `bae_store::test_devices::SYNC_OFTEN`, for a test that waits for the
    /// approval: otherwise each check waits twice as long as the one before.
    pub fn checking_often() -> Self {
        let control = Self::new();
        let often = control.join.check_often(bae_store::test_devices::SYNC_OFTEN);
        *control.often.lock().expect("a new control's lock") = Some(often);
        control
    }
}

#[cfg(test)]
impl JoinControl {
    /// Whether the control holds coven's checks often now.
    fn holds_checks_often(&self) -> bool {
        self.often.lock().unwrap().is_some()
    }
}

/// Whether a join's cancel can still take the join back at `status`: until
/// its request may have been sent, which is while it signs in, opens its
/// database and connects. After that coven keeps the join and the cancel ends in
/// `BootstrapError::JoinRequestSent`, and once the join has found its
/// approval, publishing and loading the library, nothing stops it.
pub fn join_cancellable(status: &BootstrapStatus) -> bool {
    matches!(
        status,
        BootstrapStatus::SigningIn { .. }
            | BootstrapStatus::Coven(
                coven::BootstrapStatus::Opening(_) | coven::BootstrapStatus::Connecting
            )
            | BootstrapStatus::Unanswered(coven::BootstrapStatus::Connecting)
    )
}

/// The library that the invite `code` asks a person to join. A restore or a
/// pairing code fails, as it does as a join's code.
pub fn invited_library(code: &str) -> Result<coven::StoreId, RestoreFromCodeError> {
    Ok(invite_info(&bae_members::membership::entered(code))?.metadata.store_id)
}

fn invite_info(code: &str) -> Result<coven::InviteInfo, RestoreFromCodeError> {
    coven::decode_invite_info(code)
        .map_err(|error| restore_error(coven::BootstrapError::Code(error)))
}

/// Join a library from an invite as the person named `joiner`, the name they
/// typed, which the join's request carries with the private circle it asks
/// for, named by the invite's member: coven writes the person's profile as
/// their device registers (§5.4). Dropping the call before the join finds
/// its approval keeps the join for `resume_join`; once it has, coven
/// publishes the library, which then loads, and the call returns it open
/// even when its load failed. An invite that has ended by `clock`, with no
/// join for its library under way here, ends the call with `None` before
/// any sign-in: coven sends no first request after the invite ends and would
/// end the join as soon as it was signed in. A join under way may have sent
/// its request, which coven goes on waiting for (§5.6). Once the request is
/// sent, a computer that keeps the library and does not answer ends nothing:
/// the join goes on with further calls, each on a builder of its own, and
/// `local_network` says when the app comes to the front.
pub async fn join_with_invite(
    builder: impl Fn() -> coven::CovenBuilder,
    code: &str,
    joiner: bae_store::EnteredName,
    device_name: &str,
    clock: coven::ClockRef,
    on_status: impl Fn(BootstrapStatus),
    control: &JoinControl,
    local_network: bae_own_computer::LocalNetwork,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<JoinedLibrary>, RestoreFromCodeError> {
    let mut first = builder();
    let code = &bae_members::membership::entered(code);
    // Coven refuses a restore or pairing code before the provider sign-in,
    // so the person is asked for no sign-in the join would refuse.
    let invite = invite_info(code)?;
    if clock.now() >= invite.expires_at
        && !unfinished_joins(&first, diagnostics)
            .await?
            .iter()
            .any(|join| join.metadata.store_id == invite.metadata.store_id)
    {
        return Ok(None);
    }
    let told = waiting::Told::to(on_status);
    auth::authenticate(
        &mut first,
        invite.metadata.oauth_access,
        &|status| told.sign_in(status),
        &control.sign_in.subscribe(),
        diagnostics,
    )
    .await?;
    let joined = Box::pin(coven::join_with_invite(
        loading_builder(first),
        code,
        Some(joiner.into_string()),
        &bae_members::profiles::private_circle_name(&invite.metadata.member),
        device_name,
        |status| told.step(status),
        &control.join,
    ))
    .await;
    let store = invite.metadata.store_id;
    let storage = invite.metadata.cloud_provider;
    let resume = || resume_once(builder(), store, &told, control);
    let joined = waiting::first_until_answered(
        joined.map_err(Box::new),
        &told,
        resume,
        storage,
        &clock,
        &local_network,
        control,
    )
    .await;
    admitted(joined, diagnostics)
}

/// Add this device to the person's own library from a pairing code another of
/// their devices shows. The call returns once that device approves the
/// request, with the library open. `None` ends it with no library: the
/// pairing ended first (declined, closed, lost or expired), as the code's end
/// by `clock` does before any sign-in, since coven sends no first request
/// after it. `s3_credentials` are the key the person typed, for a code that
/// carries none; the QR code carries the key. Cancelling through `control`,
/// dropping the call or failing it removes this device's copy, whether or not
/// the request was sent: approval binds nothing until the device registers
/// (§13.2).
pub async fn join_with_pairing(
    mut builder: coven::CovenBuilder,
    code: &str,
    s3_credentials: Option<coven::S3Credentials>,
    device_name: &str,
    clock: coven::ClockRef,
    on_status: impl Fn(BootstrapStatus),
    control: &JoinControl,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<coven::CovenHandle>, RestoreFromCodeError> {
    let code = &bae_members::membership::entered(code);
    // Coven refuses a restore or invite code before the provider sign-in,
    // so the person is asked for no sign-in the pairing would refuse.
    let pairing = coven::decode_pairing_info(code)
        .map_err(|error| restore_error(coven::BootstrapError::Code(error)))?;
    if clock.now() >= pairing.expires_at {
        return Ok(None);
    }
    auth::authenticate(
        &mut builder,
        pairing.metadata.oauth_access,
        &on_status,
        &control.sign_in.subscribe(),
        diagnostics,
    )
    .await?;
    Box::pin(coven::join_with_pairing(
        loading_builder(builder),
        code,
        s3_credentials,
        device_name,
        move |status| on_status(status.into()),
        &control.join,
    ))
    .await
    .map_err(|error| reported_restore_error(diagnostics, error))
}

/// A join or restore this device has under way, for the person to go on
/// with.
pub enum UnfinishedSetup {
    /// A join, as its saved invite reads.
    Join(coven::InviteInfo),
    /// A restore that stopped after it recorded itself, as its recorded
    /// restore code reads.
    Restore(coven::CodeMetadata),
}

/// The unfinished setup to go on with: a join first, so that bae goes on
/// checking for its approval, or else a restore. `library` names the library
/// that a call under way holds; `None` takes any library's, as bae starts.
/// `None` when the device has no such setup.
pub async fn unfinished_setup(
    builder: &coven::CovenBuilder,
    library: Option<coven::StoreId>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<UnfinishedSetup>, RestoreFromCodeError> {
    let wanted = |store: coven::StoreId| library.is_none_or(|library| library == store);
    let join = unfinished_joins(builder, diagnostics)
        .await?
        .into_iter()
        .find(|join| wanted(join.metadata.store_id));
    if let Some(join) = join {
        return Ok(Some(UnfinishedSetup::Join(join)));
    }
    Ok(unfinished_restores(builder, diagnostics)
        .await?
        .into_iter()
        .find(|restore| wanted(restore.store_id))
        .map(UnfinishedSetup::Restore))
}

/// The joins this device has under way, each as its saved invite reads.
async fn unfinished_joins(
    builder: &coven::CovenBuilder,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Vec<coven::InviteInfo>, RestoreFromCodeError> {
    builder.unfinished_joins().await.map_err(|error| reported_restore_error(diagnostics, error))
}

/// The join this device has under way for the library `library`, as its
/// saved invite reads, or `None` when it has none.
pub async fn unfinished_join_for(
    builder: &coven::CovenBuilder,
    library: coven::StoreId,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<coven::InviteInfo>, RestoreFromCodeError> {
    Ok(unfinished_joins(builder, diagnostics)
        .await?
        .into_iter()
        .find(|join| join.metadata.store_id == library))
}

/// Continue a join from `unfinished_setup` or `unfinished_join_for` after
/// bae restarted. coven keeps
/// the join's provider sign-in on the device beside it, so this signs in only
/// when coven asks for one: when the kept sign-in is gone, or the provider
/// refuses it. It then signs in with the access the listed join names and
/// resumes once more. While the computer that keeps the library does not
/// answer, the join goes on as `join_with_invite`'s does. Each call consumes
/// its builder, so `builder` makes one for each (§5.6).
pub async fn resume_join(
    builder: impl Fn() -> coven::CovenBuilder,
    join: &coven::InviteInfo,
    clock: coven::ClockRef,
    on_status: impl Fn(BootstrapStatus),
    control: &JoinControl,
    local_network: bae_own_computer::LocalNetwork,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<JoinedLibrary>, RestoreFromCodeError> {
    let told = waiting::Told::to(on_status);
    let store = join.metadata.store_id;
    let joined = match resume_once(builder(), store, &told, control).await {
        Err(error)
            if matches!(
                *error,
                coven::BootstrapError::OAuth(coven::OAuthError::Reauthorize(_))
            ) =>
        {
            let mut signed_in = builder();
            auth::authenticate(
                &mut signed_in,
                join.metadata.oauth_access,
                &|status| told.sign_in(status),
                &control.sign_in.subscribe(),
                diagnostics,
            )
            .await?;
            resume_once(signed_in, store, &told, control).await
        }
        resumed => resumed,
    };
    let resume = || resume_once(builder(), store, &told, control);
    let storage = join.metadata.cloud_provider;
    let joined =
        waiting::until_answered(joined, &told, resume, storage, &clock, &local_network, control)
            .await;
    admitted(joined, diagnostics)
}

/// One call of coven's that goes on with the join of `store`.
async fn resume_once<S: Fn(BootstrapStatus)>(
    builder: coven::CovenBuilder,
    store: coven::StoreId,
    told: &waiting::Told<S>,
    control: &JoinControl,
) -> waiting::Joined {
    Box::pin(loading_builder(builder).resume_join(store, |status| told.step(status), &control.join))
        .await
        .map_err(Box::new)
}

/// The restores of a library onto this device that stopped after they
/// recorded themselves, each as its recorded restore code reads.
async fn unfinished_restores(
    builder: &coven::CovenBuilder,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Vec<coven::CodeMetadata>, RestoreFromCodeError> {
    builder.unfinished_restores().await.map_err(|error| reported_restore_error(diagnostics, error))
}

/// Delete `store`'s unfinished first installation from this device: the
/// directory it kept and this device's entries for it. For a join or restore
/// that can't resume, which `unfinished_setup` and `unfinished_join_for` fail
/// on, naming it in `BootstrapError::Directory(Settings { store, .. })`
/// until it is gone. A join whose request was sent stays pending in the
/// library's storage until its invite ends, and the person's saved restore
/// code stays. Fails as `NoUnfinishedInstallation` when this device has none
/// for `store`, or a call holds it, and deletes nothing.
pub async fn discard_unfinished_installation(
    builder: &coven::CovenBuilder,
    store: coven::StoreId,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<(), RestoreFromCodeError> {
    builder
        .discard_unfinished_installation(store)
        .await
        .map_err(|error| reported_restore_error(diagnostics, error))
}

/// Finish a restore from `unfinished_setup` after bae restarted, from what
/// coven recorded: the code, the device's name, and on Dropbox and OneDrive
/// the provider sign-in. This signs in only when coven asks for one, when the
/// kept sign-in is gone or the provider refuses it, with the access the
/// listed restore names, and then resumes once more. A cancel ends the
/// restore as `restore_from_code`'s does: before this device registered,
/// coven removes what the restore kept; after, it fails as
/// `RestoreRegistered`, the restore still unfinished. A cancel while this
/// signs in gives up the sign-in only, the restore still unfinished. Each call
/// consumes its builder, so `builder` makes one for each.
pub async fn resume_restore(
    builder: impl Fn() -> coven::CovenBuilder,
    restore: &coven::CodeMetadata,
    on_status: impl Fn(BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, RestoreFromCodeError> {
    let coven_status = |status: coven::BootstrapStatus| on_status(status.into());
    let (store, coven_status) = (restore.store_id, &coven_status);
    let resume = move |builder: coven::CovenBuilder| {
        Box::pin(loading_builder(builder).resume_restore(store, coven_status, cancel))
    };
    match resume(builder()).await {
        Err(coven::BootstrapError::OAuth(coven::OAuthError::Reauthorize(_))) => {
            let mut signed_in = builder();
            let access = restore.oauth_access;
            auth::authenticate(&mut signed_in, access, &on_status, cancel, diagnostics).await?;
            resume(signed_in).await
        }
        resumed => resumed,
    }
    .map_err(|error| reported_restore_error(diagnostics, error))
}

/// What a join call came to, once coven answered it: the library it let
/// this device into, or none when the invite ended without letting it in. A
/// library coven published is the join's however its first load went: coven
/// lists it as no join, and its sync goes on with the load (§5.6).
fn admitted(
    joined: waiting::Joined,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Option<JoinedLibrary>, RestoreFromCodeError> {
    match joined.map_err(|error| coven::task::reported(diagnostics, *error)) {
        Ok(None) => Ok(None),
        Ok(Some(handle)) => Ok(Some(JoinedLibrary::Loaded(handle))),
        Err(coven::BootstrapError::Published { handle, source }) => {
            tracing::warn!(
                "the joined library is published and open, after a failure: {}",
                bae_util::error_text::CauseChain(&*source)
            );
            Ok(Some(JoinedLibrary::Published { handle, failure: source }))
        }
        Err(error) => Err(restore_error(error)),
    }
}

/// Replace this device after the caller has warned that unsent edits are discarded.
/// Coven checks storage and custody before replacing the installation. Calling
/// it again finishes a reset that stopped after it recorded itself, as
/// `resume_replacement` does; for a restore that stopped there, coven refuses
/// it and changes nothing. The reset loads the whole store from storage, as a restore does,
/// and reports how far it has come to `on_status`. The returned handle is
/// ready to open in bae; there is no post-reset notification.
pub async fn reset_device(
    builder: coven::CovenBuilder,
    store: coven::StoreId,
    device_name: &str,
    on_status: impl Fn(coven::BootstrapStatus),
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, RestoreFromCodeError> {
    loading_builder(builder)
        .reset_device(store, device_name, on_status)
        .await
        .map_err(|error| reported_restore_error(diagnostics, error))
}

/// Restore a library this device holds but can no longer send for, because
/// another of the person's devices replaced their keys. The code must be the
/// person's current restore code for this library. Coven loads the library
/// from storage under a new device id beside this device's copy, which stays
/// and opens as before until the load is complete, then takes its place. A
/// restore that fails before it recorded itself leaves this device's copy,
/// and calling again with the same code retries it; one that stopped after
/// its record is finished by calling again, or by `resume_replacement`
/// without the code. For a reset that stopped there, coven refuses it and
/// changes nothing. A cancel after this device registered fails as
/// `RestoreRegistered`, the restore still unfinished. The caller
/// closed the library and warned that edits on this device that haven't
/// synced are discarded. The copy put in place starts at a new library's
/// settings, as a reset's does: nothing carries the settings of the copy it
/// replaces. When this device's custody already holds the code's keys, the
/// call just opens the library, and that open's steps go to `on_open_progress`,
/// as any open's do; every other status goes to `on_status`.
pub async fn restore_replacing_device(
    mut builder: coven::CovenBuilder,
    store: coven::StoreId,
    code: &str,
    s3_credentials: Option<coven::S3Credentials>,
    device_name: &str,
    on_status: impl Fn(BootstrapStatus),
    on_open_progress: impl Fn(coven::Progress<coven::OpenStep>),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, RestoreFromCodeError> {
    // Coven refuses an invite or another library's code before the provider
    // sign-in, so the person is asked for no sign-in the restore would refuse.
    let code = &bae_members::membership::entered(code);
    let access = coven::restore_sign_in(store, code)
        .map_err(|error| restore_error(coven::BootstrapError::Code(error)))?;
    auth::authenticate(&mut builder, access, &on_status, cancel, diagnostics).await?;
    let status = |status| match status {
        coven::BootstrapStatus::Opening(progress) => on_open_progress(progress),
        status => on_status(status.into()),
    };
    loading_builder(builder)
        .restore_device(store, code, s3_credentials, device_name, |_| Ok(()), status, cancel)
        .await
        .map_err(|error| reported_restore_error(diagnostics, error))
}

/// Finish this device's reset or restore of `store` that stopped after it
/// recorded itself, from what coven kept on the device: with neither the
/// person's restore code nor a new sign-in. The settings a restore carries
/// were written before its record, so finishing writes nothing more. A
/// Dropbox or OneDrive sign-in the provider refuses even after its refresh
/// fails as `OAuthError::Reauthorize`, the replacement still unfinished:
/// `finish_reset_signed_in` finishes a reset then, and calling
/// `restore_replacing_device` again, with its sign-in, finishes a restore. How far the
/// load has come goes to `on_status`. A failure leaves the replacement
/// unfinished for the next call. A cancel stops only a restore, as
/// `replacement_cancellable` says: before this device registered, coven
/// gives the restore up and this device's copy is the library again; after,
/// it fails as `RestoreRegistered`, the restore still unfinished.
pub async fn resume_replacement(
    builder: coven::CovenBuilder,
    store: coven::StoreId,
    on_status: impl Fn(coven::BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, RestoreFromCodeError> {
    loading_builder(builder)
        .resume_replacement(store, on_status, cancel)
        .await
        .map_err(|error| reported_restore_error(diagnostics, error))
}

/// Finish this device's reset of `store` that stopped after it recorded
/// itself, once the provider refused the Dropbox or OneDrive sign-in coven
/// kept for it: sign in to the provider of the library's location, with the
/// access that location needs, then finish the reset through the new
/// sign-in, which coven keeps. A location with no sign-in finishes as
/// `resume_replacement` does. A cancel stops the sign-in, or a finish coven
/// hasn't started: coven goes on with a reset once it is under way.
pub async fn finish_reset_signed_in(
    installation: &coven::Coven,
    mut builder: coven::CovenBuilder,
    store: coven::StoreId,
    on_status: impl Fn(BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, RestoreFromCodeError> {
    sign_in_to_location(installation, &mut builder, store, &on_status, cancel, diagnostics).await?;
    let status = move |status: coven::BootstrapStatus| on_status(status.into());
    resume_replacement(builder, store, status, cancel, diagnostics).await
}

/// `reset_device` once the provider refused the Dropbox or OneDrive sign-in coven kept for
/// `store`: sign in to the provider of the library's location, then reset through the new
/// sign-in, which coven keeps. A cancel stops only the sign-in.
pub async fn reset_device_signed_in(
    installation: &coven::Coven,
    mut builder: coven::CovenBuilder,
    store: coven::StoreId,
    device_name: &str,
    on_status: impl Fn(BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<coven::CovenHandle, RestoreFromCodeError> {
    sign_in_to_location(installation, &mut builder, store, &on_status, cancel, diagnostics).await?;
    let status = move |status: coven::BootstrapStatus| on_status(status.into());
    reset_device(builder, store, device_name, status, diagnostics).await
}

/// Sign `builder` in to the provider of the location `store`'s library syncs to, with the
/// access that location needs. A location with no sign-in leaves `builder` as it is.
async fn sign_in_to_location(
    installation: &coven::Coven,
    builder: &mut coven::CovenBuilder,
    store: coven::StoreId,
    on_status: &impl Fn(BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<(), RestoreFromCodeError> {
    let location = coven::Coven::storage_config(&installation.store_dir(&store))
        .await
        .map_err(|error| reported_restore_error(diagnostics, coven::BootstrapError::Sync(error)))?;
    let access = location.and_then(|location| location.oauth_access());
    auth::authenticate(builder, access, on_status, cancel, diagnostics).await
}

/// Whether a cancel can still stop a reset that may sign in, at `status`:
/// while it signs in, since coven goes on with a reset once it is under way.
pub fn reset_cancellable(status: &BootstrapStatus) -> bool {
    matches!(status, BootstrapStatus::SigningIn { .. })
}

/// Whether a cancel can stop the call finishing a replacement that `by`
/// names: coven honors one finishing a restore, and checks for none once a
/// reset is under way.
pub fn replacement_cancellable(by: coven::ReplacedBy) -> bool {
    match by {
        coven::ReplacedBy::Restore => true,
        coven::ReplacedBy::Reset => false,
    }
}

/// `error`, which a coven call failed with, once the bug it carried back, if
/// any, has gone to `diagnostics`.
fn reported_restore_error(
    diagnostics: &bae_diagnostics::Diagnostics,
    error: coven::BootstrapError,
) -> RestoreFromCodeError {
    restore_error(coven::task::reported(diagnostics, error))
}

fn restore_error(error: coven::BootstrapError) -> RestoreFromCodeError {
    match error {
        coven::BootstrapError::Cancelled => RestoreFromCodeError::Cancelled,
        error => RestoreFromCodeError::Restore(Box::new(error)),
    }
}

#[cfg(test)]
#[path = "bootstrap_tests.rs"]
mod tests;
