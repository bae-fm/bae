use super::*;
use std::sync::Arc;

#[derive(Clone, uniffi::Record)]
pub struct BridgeS3Credentials {
    pub access_key_id: String,
    pub secret_access_key: String,
}
impl BridgeS3Credentials {
    pub(crate) fn into_core(self) -> coven::S3Credentials {
        coven::S3Credentials {
            access_key_id: self.access_key_id,
            secret_access_key: coven::SecretText::new(self.secret_access_key),
        }
    }
}

/// This person's restore code as their own device shows it: the code to type
/// or copy, its groups as the masked code shows them (the hidden ones as
/// dots), and the code for the QR, which holds this device's S3 key.
#[derive(Clone, uniffi::Record)]
pub struct BridgeRestoreCodeShare {
    pub code: String,
    pub masked_groups: Vec<String>,
    pub qr_text: String,
}
impl BridgeRestoreCodeShare {
    pub(crate) fn from_core(value: bae_members::membership::RestoreCodeShare) -> Self {
        Self { code: value.code, masked_groups: value.masked_groups, qr_text: value.qr_text }
    }
}

/// A code field's display text and cursor positions in UTF-16 units.
#[derive(Clone, uniffi::Record)]
pub struct BridgeCodeEditorText {
    pub text: String,
    pub original_to_display: Vec<u64>,
    pub display_to_original: Vec<u64>,
}

#[uniffi::export]
pub fn bridge_code_editor_text(code: String) -> BridgeCodeEditorText {
    let mut text = String::new();
    let mut original_to_display = vec![0];
    let mut display_to_original = vec![0];
    let mut original_byte_end = 0;
    let mut original_end = 0;
    let mut display_end = 0;
    for (character, source_byte) in bae_members::membership::grouped_code_characters(&code) {
        text.push(character);
        if let Some(start_byte) = source_byte {
            let start = original_end + code[original_byte_end..start_byte].encode_utf16().count();
            // Removed separators leave the cursor at the end of the preceding character.
            original_to_display.resize(start + 1, display_end);
            for unit in 1..=character.len_utf16() {
                original_to_display.push(display_to_original.len() as u64);
                display_to_original.push((start + unit) as u64);
            }
            original_byte_end = start_byte + character.len_utf8();
            original_end = start + character.len_utf16();
            display_end = (display_to_original.len() - 1) as u64;
        } else {
            display_to_original.push(original_end as u64);
        }
    }
    let original_length = original_end + code[original_byte_end..].encode_utf16().count();
    original_to_display.resize(original_length + 1, display_end);
    BridgeCodeEditorText { text, original_to_display, display_to_original }
}

/// A step closing or removing the open library runs, in the order they run.
/// Mirrors `bae_app_base::ClosingStep`, after the desktop's own first
/// step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeClosingStep {
    /// Stopping the servers the desktop hosts for the library.
    StoppingServers,
    /// Stopping playback, saving where it was.
    StoppingPlayback,
    /// Stopping identification and import, waiting for the file each is on.
    StoppingImports,
    /// Stopping sync, once the pass that runs has ended.
    StoppingSync,
    /// Ending the library's background work.
    FinishingWork,
    /// Closing the library's database.
    ClosingStore,
    /// Leaving the library and deleting its store on this device.
    LeavingLibrary,
    /// Deleting this device's preferences and caches for the library.
    DeletingFiles,
}

/// The step a close or a removal runs: what it is, and the `Core` table key
/// of the line the app shows while it runs.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeClosingProgress {
    pub step: BridgeClosingStep,
    pub key: String,
}

impl BridgeClosingProgress {
    pub(crate) fn new(step: BridgeClosingStep) -> Self {
        Self { step, key: step.key().to_string() }
    }
}

impl BridgeClosingStep {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::StoppingServers => "core.library.closing_step.stopping_servers",
            Self::StoppingPlayback => "core.library.closing_step.stopping_playback",
            Self::StoppingImports => "core.library.closing_step.stopping_imports",
            Self::StoppingSync => "core.library.closing_step.stopping_sync",
            Self::FinishingWork => "core.library.closing_step.finishing_work",
            Self::ClosingStore => "core.library.closing_step.closing_store",
            Self::LeavingLibrary => "core.library.closing_step.leaving_library",
            Self::DeletingFiles => "core.library.closing_step.deleting_files",
        }
    }

    pub(crate) fn from_core(step: bae_app_base::ClosingStep) -> Self {
        match step {
            #[cfg(desktop)]
            bae_app_base::ClosingStep::StoppingServers => Self::StoppingServers,
            bae_app_base::ClosingStep::StoppingPlayback => Self::StoppingPlayback,
            #[cfg(desktop)]
            bae_app_base::ClosingStep::StoppingImports => Self::StoppingImports,
            bae_app_base::ClosingStep::StoppingSync => Self::StoppingSync,
            bae_app_base::ClosingStep::FinishingWork => Self::FinishingWork,
            bae_app_base::ClosingStep::ClosingStore => Self::ClosingStore,
            bae_app_base::ClosingStep::LeavingLibrary => Self::LeavingLibrary,
            bae_app_base::ClosingStep::DeletingFiles => Self::DeletingFiles,
        }
    }
}

#[derive(Clone, uniffi::Enum)]
pub enum BridgeBootstrapResult {
    Opened {
        library: Arc<crate::OpenedLibrary>,
    },
    /// The library is published and opens, and `error` failed after: keeping
    /// it on this device, or a joined library's first load, such as one that
    /// lost its storage access, which its sync state then shows and its sync
    /// retries.
    Published {
        library: Arc<crate::OpenedLibrary>,
        error: BridgeError,
    },
    SavedCodeRemoved,
    /// The invite or pairing ended without letting this device in: declined
    /// or cancelled, expired, or the device that made it gone for good,
    /// which the joining device can't tell apart.
    Declined,
    /// A cancel came after the join's request may have been sent. The join
    /// stays under way; `unfinished_joins` lists it to resume.
    JoinRequestSent,
    /// The library's first installation on this device belongs to another
    /// call under way, which nothing changed: a join waiting for approval,
    /// which a restore can't start on, or a restore past its record, which a
    /// join can't. `unfinished_joins` or `unfinished_restores` lists it to
    /// resume, and the app goes on with it.
    CallUnderWay,
}
impl BridgeBootstrapResult {
    pub(crate) fn opened(handle: coven::CovenHandle, host: Arc<crate::BridgeHost>) -> Self {
        Self::Opened { library: Arc::new(crate::OpenedLibrary::new(handle, host)) }
    }
    /// A join's outcome: the library, with what failed once it was
    /// published, or the invite ended without letting this device in.
    pub(crate) fn joined(
        result: Result<Option<bae_app_base::JoinedLibrary>, bae_app_base::RestoreFromCodeError>,
        host: Arc<crate::BridgeHost>,
    ) -> Result<Self, BridgeError> {
        match result {
            Ok(Some(bae_app_base::JoinedLibrary::Loaded(handle))) => Ok(Self::opened(handle, host)),
            Ok(Some(bae_app_base::JoinedLibrary::Published { handle, failure })) => {
                Ok(Self::Published {
                    library: Arc::new(crate::OpenedLibrary::new(handle, host)),
                    error: BridgeError::categorized(
                        bae_diagnostics::bootstrap_category(&failure),
                        failure,
                    ),
                })
            }
            Ok(None) => Ok(Self::Declined),
            Err(error) => Self::failure(error, host),
        }
    }
    /// A pairing's outcome: the library, or the pairing ended without
    /// letting this device in.
    pub(crate) fn paired(
        result: Result<Option<coven::CovenHandle>, bae_app_base::RestoreFromCodeError>,
        host: Arc<crate::BridgeHost>,
    ) -> Result<Self, BridgeError> {
        match result {
            Ok(Some(handle)) => Ok(Self::opened(handle, host)),
            Ok(None) => Ok(Self::Declined),
            Err(error) => Self::failure(error, host),
        }
    }
    pub(crate) fn failure(
        error: bae_app_base::RestoreFromCodeError,
        host: Arc<crate::BridgeHost>,
    ) -> Result<Self, BridgeError> {
        let category = error.category();
        match error {
            bae_app_base::RestoreFromCodeError::Cancelled => Err(BridgeError::Cancelled),
            bae_app_base::RestoreFromCodeError::Restore(error) => match *error {
                coven::BootstrapError::JoinRequestSent => Ok(Self::JoinRequestSent),
                coven::BootstrapError::Directory(coven::BootstrapDirectoryError::Lock(
                    coven::StoreLockError::BootstrapPending(_),
                )) => Ok(Self::CallUnderWay),
                coven::BootstrapError::Published { handle, source } => Ok(Self::Published {
                    library: Arc::new(crate::OpenedLibrary::new(handle, host)),
                    error: BridgeError::categorized(category, source),
                }),
                error => Err(BridgeError::categorized(category, error)),
            },
        }
    }
}

/// One library's saved entry, in iCloud Keychain on Apple or Block Store on
/// Android, as listing found it. Only a
/// readable entry carries a code to restore from; either can be deleted by
/// its library id.
#[derive(Clone, uniffi::Enum)]
pub enum BridgeSavedRestoreEntry {
    Readable {
        code: Arc<BridgeSavedRestoreCode>,
    },
    /// An entry bae can't restore from, kept listed so the person can delete
    /// it.
    Unreadable {
        library_id: String,
        reason: BridgeUnreadableSavedCode,
    },
}
impl BridgeSavedRestoreEntry {
    pub(crate) fn from_core(value: coven::SavedRestoreEntry) -> Self {
        match value {
            coven::SavedRestoreEntry::Readable(saved) => {
                Self::Readable { code: Arc::new(BridgeSavedRestoreCode { saved }) }
            }
            coven::SavedRestoreEntry::Unreadable { store_id, reason } => Self::Unreadable {
                library_id: store_id.to_string(),
                reason: BridgeUnreadableSavedCode::from_core(reason),
            },
        }
    }
}

/// Why bae can't restore from a saved entry.
#[derive(Clone, Copy, uniffi::Enum)]
pub enum BridgeUnreadableSavedCode {
    /// Saved in a format bae doesn't read, such as an older one, or damaged.
    Format,
    /// Holds the code of a different library than the one it's saved under.
    OtherLibrary,
    /// Saved more than once, so reading it could give either copy.
    Ambiguous,
}
impl BridgeUnreadableSavedCode {
    fn from_core(value: coven::UnreadableSavedCode) -> Self {
        match value {
            coven::UnreadableSavedCode::Format => Self::Format,
            coven::UnreadableSavedCode::OtherStore => Self::OtherLibrary,
            coven::UnreadableSavedCode::Ambiguous => Self::Ambiguous,
        }
    }
}

/// A saved restore code bae can restore from.
#[derive(uniffi::Object)]
pub struct BridgeSavedRestoreCode {
    pub(crate) saved: coven::SavedRestoreCode,
}
#[derive(Clone, uniffi::Record)]
pub struct BridgeSavedRestoreCodeInfo {
    /// The library's name as one of the person's devices last saw it.
    pub name: String,
    pub library_id: String,
    pub location: BridgeStorageLocation,
    /// The provider sign-in restoring needs first; none on S3 and iCloud.
    pub oauth_access: Option<bae_bridge_shared::BridgeOAuthAccess>,
    pub has_s3_credentials: bool,
}
#[uniffi::export]
impl BridgeSavedRestoreCode {
    pub fn info(&self) -> BridgeSavedRestoreCodeInfo {
        BridgeSavedRestoreCodeInfo {
            name: self.saved.name.clone(),
            library_id: self.saved.store_id.to_string(),
            location: BridgeStorageLocation::from_core(self.saved.location.clone()),
            oauth_access: self
                .saved
                .location
                .oauth_access()
                .map(bae_bridge_shared::BridgeOAuthAccess::from_core),
            has_s3_credentials: self.saved.has_s3_credentials,
        }
    }
}

/// A join this device has under way, from its saved invite: shown on its
/// waiting screen, and continued with `resume_join`.
#[derive(uniffi::Object)]
pub struct BridgeUnfinishedJoin {
    pub(crate) join: coven::InviteInfo,
}
#[uniffi::export]
impl BridgeUnfinishedJoin {
    pub fn info(&self) -> crate::BridgeInviteInfo {
        crate::BridgeInviteInfo::from_core(self.join.clone())
    }
}

/// A restore of a library onto this device that stopped after it recorded
/// itself, from its recorded restore code: continued with `resume_restore`.
#[derive(uniffi::Object)]
pub struct BridgeUnfinishedRestore {
    pub(crate) restore: coven::CodeMetadata,
}
#[uniffi::export]
impl BridgeUnfinishedRestore {
    pub fn info(&self) -> crate::BridgeCodeMetadata {
        crate::BridgeCodeMetadata::from_core(self.restore.clone())
    }
}

/// The `Core` table keys of the words the recovery screens show, which no
/// value those screens hold carries: a failed open's offer to reset the
/// device, a reset or restore that stopped partway, a removal that did, and
/// the warning before a reset.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRecoveryLines {
    pub device_reset_required: String,
    pub reset_unfinished: String,
    pub restore_unfinished: String,
    pub deletion_unfinished: String,
    pub reset_warning: String,
}

/// The words of the recovery screens, as `Core` table keys.
#[uniffi::export]
pub fn bridge_recovery_lines() -> BridgeRecoveryLines {
    use super::{bridge_error_category_key as key, BridgeErrorCategory};
    BridgeRecoveryLines {
        device_reset_required: key(BridgeErrorCategory::DeviceResetRequired),
        reset_unfinished: key(BridgeErrorCategory::ReplacementUnfinished {
            by: BridgeReplacedBy::Reset,
        }),
        restore_unfinished: key(BridgeErrorCategory::ReplacementUnfinished {
            by: BridgeReplacedBy::Restore,
        }),
        deletion_unfinished: key(BridgeErrorCategory::DeletionUnfinished),
        reset_warning: "core.sync.reset_device.warning".to_string(),
    }
}

/// Core's decision to reset this copy at once: sync found that another
/// installation uses this device's id and this copy is the one behind. The
/// app closes the library, runs the device reset with no warning, and once
/// the library opens again shows `notice`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCopyReset {
    /// What to show once the library opens again. `None` when nothing was
    /// unsent, and then nothing shows.
    pub notice: Option<BridgeCopyResetNotice>,
}

/// The notice bae shows after a library finds its device id in use and
/// resets right away: its first sentence, then one sentence for each kind of
/// unsent work the reset discarded. The app looks up the words of each
/// sentence by its `Core` table key and joins them with a space. Mirrors
/// `CopyResetNotice`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCopyResetNotice {
    pub intro_key: String,
    pub counts: Vec<bae_bridge_shared::BridgeCountLabel>,
}

mirror_struct! {
    BridgeCopyResetNotice = bae_sync_status::CopyResetNotice,
    from_core: fn,
    fields: { intro_key, counts },
}

impl BridgeCopyReset {
    /// The reset of a copy that did not send `unsent`.
    pub fn from_core(unsent: coven::UnsentWork) -> Self {
        Self {
            notice: bae_sync_status::CopyResetNotice::of(unsent)
                .map(BridgeCopyResetNotice::from_core),
        }
    }
}
