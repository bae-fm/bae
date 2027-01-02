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

/// A code field's display text and cursor positions in UTF-16 units.
#[derive(Clone, uniffi::Record)]
pub struct BridgeCodeEditorText {
    pub text: String,
    pub original_to_display: Vec<u64>,
    pub display_to_original: Vec<u64>,
}

#[uniffi::export]
pub fn bridge_code_editor_text(code: String) -> BridgeCodeEditorText {
    let bae_members::membership::GroupedCodePositions {
        text,
        original_to_display,
        display_to_original,
    } = bae_members::membership::grouped_code_positions(&code);
    let original_to_display = utf16_code_positions(&original_to_display, &code, &text);
    let display_to_original = utf16_code_positions(&display_to_original, &text, &code);
    BridgeCodeEditorText { text, original_to_display, display_to_original }
}

/// Translate the mapped character boundaries to UTF-16. A two-unit character
/// also maps its interior offset to the interior of the same character.
fn utf16_code_positions(boundaries: &[usize], from: &str, to: &str) -> Vec<u64> {
    let to_offsets: Vec<u64> = std::iter::once(0)
        .chain(to.chars().scan(0, |offset, character| {
            *offset += character.len_utf16() as u64;
            Some(*offset)
        }))
        .collect();
    let mut offsets = vec![to_offsets[boundaries[0]]];
    for (character, pair) in from.chars().zip(boundaries.windows(2)) {
        let end = to_offsets[pair[1]];
        let units = character.len_utf16();
        if pair[0] == pair[1] {
            offsets.extend(std::iter::repeat_n(end, units));
        } else {
            offsets.extend(end + 1 - units as u64..=end);
        }
    }
    offsets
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
    /// Ending the library's background work.
    FinishingWork,
    /// Closing the library's database, which stops sync and drops what waits
    /// on the provider.
    ClosingStore,
    /// Leaving the library: telling its other devices this one is gone.
    LeavingLibrary,
    /// Deleting the library's files on this device: its store's, then this
    /// device's preferences and caches for it.
    DeletingFiles,
}

/// The step a close or a removal runs: what it is, the `Core` table key of
/// the line the app shows while it runs, and, while a removal deletes files,
/// the share of them it has deleted.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeClosingProgress {
    pub step: BridgeClosingStep,
    pub key: String,
    /// From 0 to 1, for a bar or ring to fill to; `None` for a step that
    /// counts nothing.
    pub fraction: Option<f64>,
}

impl BridgeClosingProgress {
    /// The step core's `step` is, with the share it counts.
    pub(crate) fn from_core(step: bae_app_base::ClosingStep) -> Self {
        let fraction = match step {
            bae_app_base::ClosingStep::DeletingFiles { done, total } => {
                bae_types::progress::step_share(done, total)
            }
            _ => None,
        };
        let step = BridgeClosingStep::from_core(step);
        Self { step, key: step.key().to_string(), fraction }
    }
}

impl BridgeClosingStep {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::StoppingServers => "core.library.closing_step.stopping_servers",
            Self::StoppingPlayback => "core.library.closing_step.stopping_playback",
            Self::StoppingImports => "core.library.closing_step.stopping_imports",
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
            bae_app_base::ClosingStep::FinishingWork => Self::FinishingWork,
            bae_app_base::ClosingStep::ClosingStore => Self::ClosingStore,
            bae_app_base::ClosingStep::LeavingLibrary => Self::LeavingLibrary,
            bae_app_base::ClosingStep::DeletingFiles { .. } => Self::DeletingFiles,
        }
    }
}

/// A library that a device reset left ready to open.
#[derive(Clone, uniffi::Record)]
pub struct BridgePreparedLibrary {
    pub library: Arc<crate::OpenedLibrary>,
    /// What failed once the library was published: keeping it on this device.
    pub warning: Option<BridgeError>,
}
impl BridgePreparedLibrary {
    /// The library that `loading` published, with what failed after that.
    pub(crate) fn loaded(
        loading: Result<coven::CovenHandle, bae_app_base::RestoreFromCodeError>,
        host: Arc<crate::BridgeHost>,
    ) -> Result<Self, BridgeError> {
        let error = match loading {
            Ok(handle) => {
                let library = Arc::new(crate::OpenedLibrary::new(handle, host));
                return Ok(Self { library, warning: None });
            }
            Err(error) => error,
        };
        let category = error.category();
        match error {
            bae_app_base::RestoreFromCodeError::Cancelled => Err(BridgeError::Cancelled),
            bae_app_base::RestoreFromCodeError::Restore(error) => match *error {
                coven::BootstrapError::Published { handle, source } => Ok(Self {
                    library: Arc::new(crate::OpenedLibrary::new(handle, host)),
                    warning: Some(BridgeError::categorized(
                        category,
                        &bae_diagnostics::ByCause(&source),
                    )),
                }),
                error => Err(BridgeError::categorized(category, &bae_diagnostics::ByCause(&error))),
            },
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
    /// The library's first installation on this device is `setup`, which is
    /// under way, and the app goes on with it. It is the join itself when a
    /// cancel came after its request may have been sent. Otherwise it is
    /// another call's, which nothing changed: a join waiting for approval,
    /// which a restore can't start on, or a restore past its record, which a
    /// join can't.
    UnderWay {
        setup: BridgeUnfinishedSetup,
    },
}
impl BridgeBootstrapResult {
    pub(crate) fn opened(handle: coven::CovenHandle, host: Arc<crate::BridgeHost>) -> Self {
        Self::Opened { library: Arc::new(crate::OpenedLibrary::new(handle, host)) }
    }
    /// The outcome of a join of the library `store`: the library, with what
    /// failed once it was published, the invite that ended without letting
    /// this device in, or the join itself, still under way after a cancel.
    pub(crate) async fn joined(
        result: Result<Option<bae_app_base::JoinedLibrary>, bae_app_base::RestoreFromCodeError>,
        store: coven::StoreId,
        host: Arc<crate::BridgeHost>,
    ) -> Result<Self, BridgeError> {
        match result {
            Ok(Some(bae_app_base::JoinedLibrary::Loaded(handle))) => Ok(Self::opened(handle, host)),
            Ok(Some(bae_app_base::JoinedLibrary::Published { handle, failure })) => {
                Ok(Self::Published {
                    library: Arc::new(crate::OpenedLibrary::new(handle, host)),
                    error: BridgeError::categorized(
                        bae_diagnostics::bootstrap_category(&failure),
                        &bae_diagnostics::ByCause(&failure),
                    ),
                })
            }
            Ok(None) => Ok(Self::Declined),
            Err(bae_app_base::RestoreFromCodeError::Restore(error))
                if matches!(*error, coven::BootstrapError::JoinRequestSent) =>
            {
                let join = host.unfinished_join(store).await?;
                let setup = join.map(|join| BridgeUnfinishedSetup::Join { join });
                host.under_way(setup, "the sent request left no unfinished join")
            }
            Err(error) => Self::failure(error, host).await,
        }
    }
    /// A pairing's outcome: the library, or the pairing ended without
    /// letting this device in.
    pub(crate) async fn paired(
        result: Result<Option<coven::CovenHandle>, bae_app_base::RestoreFromCodeError>,
        host: Arc<crate::BridgeHost>,
    ) -> Result<Self, BridgeError> {
        match result {
            Ok(Some(handle)) => Ok(Self::opened(handle, host)),
            Ok(None) => Ok(Self::Declined),
            Err(error) => Self::failure(error, host).await,
        }
    }
    pub(crate) async fn failure(
        error: bae_app_base::RestoreFromCodeError,
        host: Arc<crate::BridgeHost>,
    ) -> Result<Self, BridgeError> {
        let category = error.category();
        match error {
            bae_app_base::RestoreFromCodeError::Cancelled => Err(BridgeError::Cancelled),
            bae_app_base::RestoreFromCodeError::Restore(error) => match *error {
                coven::BootstrapError::Directory(coven::BootstrapDirectoryError::Lock(
                    coven::StoreLockError::BootstrapPending(store),
                )) => {
                    let setup = host.unfinished_setup_of(Some(store)).await?;
                    host.under_way(setup, "the call under way is no unfinished join or restore")
                }
                coven::BootstrapError::Published { handle, source } => Ok(Self::Published {
                    library: Arc::new(crate::OpenedLibrary::new(handle, host)),
                    error: BridgeError::categorized(category, &bae_diagnostics::ByCause(&source)),
                }),
                error => Err(BridgeError::categorized(category, &bae_diagnostics::ByCause(&error))),
            },
        }
    }
}

/// The saved restore entries of this device, in the order coven lists them.
#[derive(Clone, uniffi::Record)]
pub struct BridgeSavedRestoreListing {
    pub entries: Vec<BridgeSavedRestoreEntry>,
    /// Whether any entry is saved.
    pub has_entries: bool,
}
impl BridgeSavedRestoreListing {
    pub(crate) fn from_core(entries: Vec<coven::SavedRestoreEntry>) -> Self {
        Self {
            has_entries: !entries.is_empty(),
            entries: entries.into_iter().map(BridgeSavedRestoreEntry::from_core).collect(),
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
    /// Where the library is stored; none when a computer keeps it that had
    /// served no device yet as it made the code, which then lacks its name.
    pub location: Option<BridgeStorageLocation>,
    /// The provider sign-in restoring needs first; none on S3 and iCloud.
    pub oauth_access: Option<bae_bridge_shared::BridgeOAuthAccess>,
    /// Where the library's S3 key comes from: the app asks for it when the
    /// person types it.
    pub s3_key: crate::BridgeCodeS3Key,
}
#[uniffi::export]
impl BridgeSavedRestoreCode {
    pub fn info(&self) -> BridgeSavedRestoreCodeInfo {
        BridgeSavedRestoreCodeInfo {
            name: self.saved.name.clone(),
            library_id: self.saved.store_id.to_string(),
            location: BridgeStorageLocation::of_code(self.saved.location.clone()),
            oauth_access: self
                .saved
                .location
                .oauth_access()
                .map(bae_bridge_shared::BridgeOAuthAccess::from_core),
            s3_key: crate::BridgeCodeS3Key::from_core(bae_app_base::sync::CodeS3Key::of_saved(
                &self.saved,
            )),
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

/// The unfinished setup for the app to go on with, from
/// `BridgeHost::unfinished_setup`.
#[derive(Clone, uniffi::Enum)]
pub enum BridgeUnfinishedSetup {
    Join { join: std::sync::Arc<BridgeUnfinishedJoin> },
    Restore { restore: std::sync::Arc<BridgeUnfinishedRestore> },
}

impl BridgeUnfinishedSetup {
    pub(crate) fn from_core(setup: bae_app_base::UnfinishedSetup) -> Self {
        match setup {
            bae_app_base::UnfinishedSetup::Join(join) => {
                Self::Join { join: std::sync::Arc::new(BridgeUnfinishedJoin { join }) }
            }
            bae_app_base::UnfinishedSetup::Restore(restore) => {
                Self::Restore { restore: std::sync::Arc::new(BridgeUnfinishedRestore { restore }) }
            }
        }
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
/// device, a restore or a removal that stopped partway, and the warning before
/// a reset. `bridge_reset_words` has the words that name where a reset loads
/// the library from.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRecoveryLines {
    pub device_reset_required: String,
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
        restore_unfinished: key(BridgeErrorCategory::ReplacementUnfinished {
            by: BridgeReplacedBy::Restore,
        }),
        deletion_unfinished: key(BridgeErrorCategory::DeletionUnfinished),
        reset_warning: "core.sync.reset_device.warning".to_string(),
    }
}
