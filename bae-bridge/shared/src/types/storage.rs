#[cfg(any(test, feature = "oauth-providers"))]
use super::BridgeError;

/// Provider location without credentials, as recorded by coven.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageLocation {
    S3 {
        bucket: String,
        region: String,
        endpoint: Option<String>,
        profile: Option<BridgeS3Profile>,
    },
    Dropbox {
        location: BridgeDropboxLocation,
        /// The signed-in account's email; display only, none before setup.
        account_label: Option<String>,
        /// The shared folder's name and web address as the latest connection
        /// read them; none before setup and in the App folder.
        folder_label: Option<BridgeFolderLabel>,
    },
    OneDrive {
        drive_id: String,
        folder_id: String,
        /// The signed-in account's mail or principal name; display only, none
        /// before setup.
        account_label: Option<String>,
        /// The folder's name and web address as the latest connection read
        /// them; none before setup.
        folder_label: Option<BridgeFolderLabel>,
    },
    CloudKit {
        container: String,
        owner: String,
        zone: String,
    },
    /// On one of the person's own computers, which keeps the library.
    OwnComputer {
        /// The computer's name; none on the computer itself, which its own
        /// screens call this Mac or this computer.
        computer: Option<String>,
    },
    /// At bae cloud, the storage service that bae's makers run.
    StorageService,
}

impl BridgeStorageLocation {
    /// On this computer, which keeps the library.
    pub const KEPT_HERE: Self = Self::OwnComputer { computer: None };

    /// Where a library that this device doesn't keep is stored. A record of
    /// another computer without its name is damaged, and never reads as this
    /// one.
    pub fn from_core(value: coven::StorageConfig) -> Result<Self, bae_store::DbError> {
        Self::of_code(value).ok_or_else(|| {
            bae_store::DbError::unreadable("the computer that keeps the library", "no name")
        })
    }

    /// Where the library of a code is stored. None for a code that a computer
    /// made before it first served the library: it has the computer's key, by
    /// which a device finds it, and no name.
    pub fn of_code(value: coven::StorageConfig) -> Option<Self> {
        Some(match value {
            coven::StorageConfig::S3 { bucket, region, endpoint, profile } => Self::S3 {
                bucket,
                region,
                endpoint: endpoint.map(Into::into),
                profile: profile.map(BridgeS3Profile::from_core),
            },
            coven::StorageConfig::Dropbox { location, account_label, folder_label } => {
                Self::Dropbox {
                    location: BridgeDropboxLocation::from_core(location),
                    account_label,
                    folder_label: folder_label.map(BridgeFolderLabel::from_core),
                }
            }
            coven::StorageConfig::OneDrive { drive_id, folder_id, account_label, folder_label } => {
                Self::OneDrive {
                    drive_id,
                    folder_id,
                    account_label,
                    folder_label: folder_label.map(BridgeFolderLabel::from_core),
                }
            }
            coven::StorageConfig::CloudKit { container, owner, zone } => {
                Self::CloudKit { container, owner, zone }
            }
            coven::StorageConfig::OwnComputer { key: _, addresses } => {
                Self::OwnComputer { computer: Some(addresses?.name().to_owned()) }
            }
            coven::StorageConfig::StorageService { .. } => Self::StorageService,
        })
    }

    // Read only by the OAuth storage calls and by the tests of the crossing.
    #[cfg(any(test, feature = "oauth-providers"))]
    pub fn into_core(self) -> Result<coven::StorageConfig, BridgeError> {
        Ok(match self {
            Self::S3 { bucket, region, endpoint, profile } => bae_sync_status::s3_location(
                bucket,
                region,
                endpoint,
                profile.map(BridgeS3Profile::into_core),
            )
            .map_err(BridgeError::config)?,
            // A location the app passes names a folder to set up or list. A
            // folder's label is coven's reading of it, never the app's input:
            // setup reads it itself, replacing any passed (coven §20.2).
            Self::Dropbox { location, account_label, folder_label: _ } => {
                coven::StorageConfig::Dropbox {
                    location: location.into_core(),
                    account_label,
                    folder_label: None,
                }
            }
            Self::OneDrive { drive_id, folder_id, account_label, folder_label: _ } => {
                coven::StorageConfig::OneDrive {
                    drive_id,
                    folder_id,
                    account_label,
                    folder_label: None,
                }
            }
            Self::CloudKit { container, owner, zone } => {
                coven::StorageConfig::CloudKit { container, owner, zone }
            }
            // The app names no computer to set up or list: coven makes the
            // location of one as its own setup runs.
            Self::OwnComputer { .. } => {
                return Err(BridgeError::config(
                    "a computer that keeps a library has no folder to list",
                ))
            }
            Self::StorageService => {
                return Err(BridgeError::config("a storage service has no folder to list"))
            }
        })
    }
}

/// A Dropbox shared folder's or a OneDrive folder's name and web address, as
/// the signed-in account named them at this device's latest connection.
/// Display only: coven never reaches storage through them. Mirrors
/// `coven::FolderLabel`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFolderLabel {
    /// The provider's name for the folder.
    pub name: String,
    /// Where the folder opens in a browser: an https address.
    pub web_url: String,
}

impl BridgeFolderLabel {
    pub(crate) fn from_core(label: coven::FolderLabel) -> Self {
        let coven::FolderLabel { name, web_url } = label;
        Self { name, web_url: web_url.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDropboxLocation {
    AppFolder,
    SharedFolder { namespace_id: String },
}

mirror_enum! {
    BridgeDropboxLocation = coven::DropboxLocation,
    from_core: fn,
        into_core: fn,
    variants: { AppFolder, SharedFolder { namespace_id } },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3Profile {
    Named { profile: BridgeS3ProfileName },
    Custom { settings: BridgeS3Settings },
}

mirror_enum! {
    BridgeS3Profile = coven::S3Profile,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Named(profile: (BridgeS3ProfileName)), Custom(settings: (BridgeS3Settings)) },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeS3Settings {
    pub signing: BridgeS3Signing,
    pub single_put: BridgeS3SinglePut,
    pub copy_publication: BridgeS3CopyPublication,
    pub multipart_timestamp: BridgeS3MultipartTimestamp,
    pub checksums: BridgeS3Checksums,
    pub listing: BridgeS3Listing,
    pub revision: BridgeS3Revision,
    pub response_headers: BridgeS3ResponseHeaders,
    pub request_checksums: bool,
}

mirror_struct! {
    BridgeS3Settings = coven::S3Settings,
    from_core: pub fn,
    into_core: pub fn,
    fields: {
        signing: (BridgeS3Signing), single_put: (BridgeS3SinglePut),
        copy_publication: (BridgeS3CopyPublication), multipart_timestamp: (BridgeS3MultipartTimestamp),
        checksums: (BridgeS3Checksums), listing: (BridgeS3Listing), revision: (BridgeS3Revision),
        response_headers: (BridgeS3ResponseHeaders), request_checksums,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3CopyPublication {
    Never,
    Multipart { condition: BridgeS3CopyCondition },
    Every { condition: BridgeS3CopyCondition },
}

mirror_enum! {
    BridgeS3CopyPublication = coven::S3CopyPublication,
    from_core: fn, into_core: fn,
    variants: { Never, Multipart(condition: (BridgeS3CopyCondition)), Every(condition: (BridgeS3CopyCondition)) },
}

/// A step of setting up storage, in the order they run. Mirrors
/// `coven::StorageSetupStep`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageSetupStep {
    /// Creating or reconnecting a library on an S3 bucket, a Dropbox shared
    /// folder or a OneDrive folder: checking the location holds nothing but
    /// this library, which has it to itself.
    CheckingLocation,
    /// S3: probing the service for the settings the location needs.
    DetectingSettings,
    /// iCloud, creating the library: reading the account and saving its zone.
    PreparingZone,
    /// Dropbox or OneDrive: reading the signed-in account's name.
    ReadingAccount,
    /// Connecting and checking the provider with a test object.
    Connecting,
    /// Creating the library in storage.
    CreatingStore,
    /// Reconnecting: loading what other devices published, a step of loading.
    Loading { step: crate::BridgeLoadStep },
    /// Reconnecting with changed access: publishing it.
    RecordingAccess,
}

impl BridgeStorageSetupStep {
    fn key(&self) -> &'static str {
        match self {
            Self::CheckingLocation => "core.library.storage_setup_step.checking_location",
            Self::DetectingSettings => "core.library.storage_setup_step.detecting_settings",
            Self::PreparingZone => "core.library.storage_setup_step.preparing_zone",
            Self::ReadingAccount => "core.library.storage_setup_step.reading_account",
            Self::Connecting => "core.library.storage_setup_step.connecting",
            Self::CreatingStore => "core.library.storage_setup_step.creating_store",
            Self::Loading { step } => step.key(),
            Self::RecordingAccess => "core.library.storage_setup_step.recording_access",
        }
    }
}

/// How far a storage setup has come: its step, how many of the step's units
/// are done out of its total, and the share of them done that its bar fills
/// to. A step other than `Loading` is one unit. Its stream's one key, `""`,
/// holds it while a step runs.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeStorageSetupProgress {
    pub step: BridgeStorageSetupStep,
    /// The `Core` table key of the step's line, over the progress bar; a
    /// loading step's is the load step's own.
    pub key: String,
    pub done: u64,
    pub total: u64,
    /// The share of the step's units done, from 0 to 1; `None` for a step of
    /// one unit, whose bar moves without a count.
    pub fraction: Option<f64>,
}

impl BridgeStorageSetupProgress {
    pub fn from_core(value: coven::Progress<coven::StorageSetupStep>) -> Self {
        use coven::StorageSetupStep as Step;
        let fraction = bae_sync_status::storage_setup_share(&value);
        let step = match value.step {
            Step::CheckingLocation => BridgeStorageSetupStep::CheckingLocation,
            Step::DetectingSettings => BridgeStorageSetupStep::DetectingSettings,
            Step::PreparingZone => BridgeStorageSetupStep::PreparingZone,
            Step::ReadingAccount => BridgeStorageSetupStep::ReadingAccount,
            Step::Connecting => BridgeStorageSetupStep::Connecting,
            Step::CreatingStore => BridgeStorageSetupStep::CreatingStore,
            Step::Loading(step) => {
                BridgeStorageSetupStep::Loading { step: crate::BridgeLoadStep::from_core(step) }
            }
            Step::RecordingAccess => BridgeStorageSetupStep::RecordingAccess,
        };
        Self { key: step.key().to_string(), step, done: value.done, total: value.total, fraction }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3ProfileName {
    Aws,
    Gcs,
    R2,
    RustFs,
    SeaweedFs,
    CephRgw,
    VersityGw,
}

mirror_enum! {
    BridgeS3ProfileName = coven::S3ProfileName,
    from_core: fn, into_core: fn,
    variants: { Aws, Gcs, R2, RustFs, SeaweedFs, CephRgw, VersityGw },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3Signing {
    AwsSigV4,
    GoogleHmac,
}

mirror_enum! {
    BridgeS3Signing = coven::S3Signing,
    from_core: pub fn, into_core: fn,
    variants: { AwsSigV4, GoogleHmac },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3SinglePut {
    IfNoneMatch,
    GenerationMatch,
}

mirror_enum! {
    BridgeS3SinglePut = coven::S3SinglePut,
    from_core: pub fn, into_core: fn,
    variants: { IfNoneMatch, GenerationMatch },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3CopyCondition {
    IfNoneMatch,
    GenerationMatch,
    CloudflareIfNoneMatch,
}

mirror_enum! {
    BridgeS3CopyCondition = coven::S3CopyCondition,
    from_core: pub fn, into_core: fn,
    variants: { IfNoneMatch, GenerationMatch, CloudflareIfNoneMatch },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3MultipartTimestamp {
    Completion,
    Start,
}

mirror_enum! {
    BridgeS3MultipartTimestamp = coven::S3MultipartTimestamp,
    from_core: fn, into_core: fn,
    variants: { Completion, Start },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3Checksums {
    ScopeStated,
    UnstatedIgnored,
    Absent,
}

mirror_enum! {
    BridgeS3Checksums = coven::S3Checksums,
    from_core: fn, into_core: fn,
    variants: { ScopeStated, UnstatedIgnored, Absent },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3Listing {
    V2,
    V1,
}

mirror_enum! {
    BridgeS3Listing = coven::S3Listing,
    from_core: pub fn, into_core: fn,
    variants: { V2, V1 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3Revision {
    ETag,
    Generation,
}

mirror_enum! {
    BridgeS3Revision = coven::S3Revision,
    from_core: fn, into_core: fn,
    variants: { ETag, Generation },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3ResponseHeaders {
    S3,
    Google,
}

mirror_enum! {
    BridgeS3ResponseHeaders = coven::S3ResponseHeaders,
    from_core: fn, into_core: fn,
    variants: { S3, Google },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeS3BucketVersioning {
    Disabled,
    Enabled,
    Suspended,
    Unavailable,
}

mirror_enum! {BridgeS3BucketVersioning=coven::S3BucketVersioning,from_core:pub fn,into_core:pub fn,variants:{Disabled,Enabled,Suspended,Unavailable},}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageCheck {
    Create,
    CreateOnce,
    ConditionalReplace,
    Read,
    ReadRange,
    List,
    Delete,
    MultipartCreateOnce,
    PublicationTime,
    Behavior,
}

mirror_enum! {BridgeStorageCheck=coven::StorageCheck,from_core:pub fn,into_core:pub fn,variants:{Create,CreateOnce,ConditionalReplace,Read,ReadRange,List,Delete,MultipartCreateOnce,PublicationTime,Behavior},}
