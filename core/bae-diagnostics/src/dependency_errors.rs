//! [`TypedError`] for the errors of the crates this one depends on: std's,
//! SQLite's, coven's and the store's.

use std::error::Error;

use crate::{error_kind, ErrorFields, ErrorKind, TypedError};

impl ErrorFields {
    /// Record what `cause` and its own causes say, for a cause known only as
    /// an error: the first of a type named here records itself and what is
    /// below it. An error of no type named here adds nothing, since its text
    /// could name anything.
    pub fn cause(&mut self, cause: &(dyn Error + 'static)) {
        macro_rules! record_first_known {
            ($error:ident: $($known:ty),+) => {
                $(
                    if let Some(known) = $error.downcast_ref::<$known>() {
                        return known.record(self);
                    }
                )+
            };
        }
        let mut next = Some(cause);
        while let Some(error) = next {
            record_first_known!(error:
                std::io::Error,
                rusqlite::Error,
                coven::CovenError,
                coven::DbError,
                coven::SyncError,
                coven::FileReadError,
                coven::StorageError,
                coven::StoreCreationError,
                coven::StoreLockError,
                coven::DeviceOnlyError,
                bae_store::DbError
            );
            next = error.source();
        }
    }
}

impl TypedError for std::io::Error {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self.kind(),
            std::io::ErrorKind {
                NotFound,
                PermissionDenied,
                ConnectionRefused,
                ConnectionReset,
                HostUnreachable,
                NetworkUnreachable,
                ConnectionAborted,
                NotConnected,
                AddrInUse,
                AddrNotAvailable,
                NetworkDown,
                BrokenPipe,
                AlreadyExists,
                WouldBlock,
                NotADirectory,
                IsADirectory,
                DirectoryNotEmpty,
                ReadOnlyFilesystem,
                StaleNetworkFileHandle,
                InvalidInput,
                InvalidData,
                TimedOut,
                WriteZero,
                StorageFull,
                NotSeekable,
                QuotaExceeded,
                FileTooLarge,
                ResourceBusy,
                ExecutableFileBusy,
                Deadlock,
                CrossesDevices,
                TooManyLinks,
                InvalidFilename,
                ArgumentListTooLong,
                Interrupted,
                Unsupported,
                UnexpectedEof,
                OutOfMemory,
                Other,
            } else unlisted
        ));
        if matches!(
            self.kind(),
            std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded
        ) {
            fields.mark_full_disk();
        }
        if let Some(number) = self.raw_os_error() {
            fields.set("system_error", &number);
        }
        // `source` would skip the error an `io::Error` wraps.
        if let Some(wrapped) = self.get_ref() {
            fields.cause(wrapped);
        }
    }
}

impl TypedError for rusqlite::Error {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            rusqlite::Error {
                SqliteFailure,
                SqliteSingleThreadedMode,
                FromSqlConversionFailure,
                IntegralValueOutOfRange,
                Utf8Error,
                NulError,
                InvalidParameterName,
                InvalidPath,
                ExecuteReturnedResults,
                QueryReturnedNoRows,
                QueryReturnedMoreThanOneRow,
                InvalidColumnIndex,
                InvalidColumnName,
                InvalidColumnType,
                StatementChangedRows,
                InvalidParameterType,
                UserFunctionError,
                ToSqlConversionFailure,
                InvalidQuery,
                UnwindingPanic,
                GetAuxWrongType,
                MultipleStatement,
                InvalidParameterCount,
                SqlInputError,
                InvalidDatabaseIndex,
            } else unlisted
        ));
        match self {
            Self::SqliteFailure(error, _) | Self::SqlInputError { error, .. } => {
                if bae_store::database_failure::sqlite_disk_full(error) {
                    fields.mark_full_disk();
                }
                fields.set("sqlite_code", &error.extended_code);
            }
            _ => {
                if let Some(source) = self.source() {
                    fields.cause(source);
                }
            }
        }
    }
}

impl TypedError for coven::task::TaskFailed {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, coven::task::TaskFailed { Panicked, Shutdown }));
        match self {
            Self::Panicked(bug) => bug.record(fields),
            Self::Shutdown(_) => {}
        }
    }
}

impl TypedError for coven::task::Bug {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(name coven::task::Bug));
        match (&self.kind, &self.location) {
            (coven::task::BugKind::Found, Some(location)) => fields.set("found_at", location),
            (coven::task::BugKind::Found | coven::task::BugKind::Panic, _) => {}
        }
    }
}

impl TypedError for coven::CovenError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::CovenError {
                Key,
                Rollback,
                FileCleanup,
                Database,
                Sync,
                Migration,
                CovenSchema,
                Settings,
                File,
                Lock,
                MissingConfiguration,
                DeviceKeyMissing,
                MemberKeysMissing,
                DeviceLocked,
                Shutdown,
                Bug,
                NetworkWatch,
                BuildIdentity,
            }
        ));
        match self {
            Self::Database(error) => error.record(fields),
            Self::Sync(error) => error.record(fields),
            Self::Lock(error) => error.record(fields),
            Self::Bug(bug) => bug.record(fields),
            Self::Rollback { operation, .. } => operation.record(fields),
            Self::FileCleanup { write, .. } => write.record(fields),
            Self::Key(error) => fields.cause(error),
            Self::Migration(error) => fields.cause(error),
            Self::CovenSchema(error) => fields.cause(error),
            Self::Settings(error) => fields.cause(error),
            Self::File(error) => fields.cause(error),
            Self::NetworkWatch(error) => fields.cause(error),
            Self::BuildIdentity(error) => fields.cause(error),
            Self::MissingConfiguration { .. }
            | Self::DeviceKeyMissing { .. }
            | Self::MemberKeysMissing { .. }
            | Self::DeviceLocked { .. }
            | Self::Shutdown(_) => {}
        }
    }
}

impl TypedError for coven::DbError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::DbError {
                ClaimPending,
                NoClaim,
                ProviderRequestRunning,
                ClaimUnsettled,
                ClaimNumberExhausted,
                WriteNumberExhausted,
                InvalidClaimCoverage,
                SequenceGap,
                WriteWaiting,
                StateEncoding,
                StatePersistence,
                RollbackFailed,
                CheckpointFailed,
                StatisticsFailed,
                MemoryJudgingFailed,
                WallTimer,
                Thread,
                ClaimRead,
                StoreClosed,
                Shutdown,
                Bug,
                StoreFailed,
                Sqlite,
                DamagedDatabase,
                Invariant,
                StoreSettingsMismatch,
                Schema,
                PreparedElsewhere,
                DeviceOnlyUnreferenced,
                PinChanged,
                StepFailed,
                StatementFailed,
                InternalTable,
                TriggerTarget,
                SyncedTableInBulkWrite,
                SyncedTableBeforeCommit,
                BeforeCommitOrder,
                TransactionEnded,
                StatementForbidden,
                CompiledSchemaDiffers,
                CompiledSchemaUnchecked,
                UndecodableFootprint,
                WalUnavailable,
                SqliteSettingOutOfRange,
                ReservedCollation,
                DuplicateCollation,
                ReservedFunction,
                DuplicateFunction,
                ConstantFunction,
                VersionChangeRefused,
                VersionNotRebuilt,
                ClockOutOfRange,
                InputBudgetExceeded,
                TooLarge,
                TotalTooLarge,
                ReferenceAudience,
                DeletedCircle,
                NotInCircle,
                NotRegistered,
                AudienceReloading,
                NotOwner,
                NotAdmin,
                InvalidForeignKeyEffect,
                KeyNotUuid,
                InvalidAudience,
                InvalidWrite,
                MissingWriteSources,
                WriteFormat,
                MigrationKindMismatch,
                MigrationReadsAcross,
                RebuildHeader,
                UnrecordedRow,
                MigrationReference,
                MigrationDuplicateColumn,
                MigrationColumnMissing,
                MigrationPrimaryKeyMissing,
                MigrationKeyArity,
                MigrationTableMissing,
                MigrationReferenceCollision,
                DismissedRowChanged,
                FileWriteOnce,
                UserFileMissing,
                UserFileChanged,
                UndeclaredNamespace,
                NamespaceKind,
                FileNameReused,
                FileUnreferenced,
                FileUnknown,
                FileAbsent,
                NotThisDevice,
                NotDeviceOnlyHere,
                FileInMove,
                BoundFileTooLarge,
                DeviceOnly,
                MoveUnknown,
                MoveFinished,
                MoveBound,
                NotInCloud,
                StoredHere,
                StagedBeforeSetup,
                StorageFolder,
                NoLongerStored,
                CopyPathTaken,
                Disk,
                FileKey,
                Lock,
                FileCleanup,
                StagingCleanup,
                OperationChanged,
                OperationRunning,
                OperationUnknown,
                MemberKeysChanging,
                CaptureChanged,
                RaiseWaiting,
                Snapshot,
                Closing,
                Rollback,
                FillFailed,
                UndeclaredTable,
                VerdictsChanged,
                ConversionFailed,
            }
        ));
        match self {
            Self::Sqlite(error) => error.record(fields),
            Self::Thread(error) | Self::ClaimRead(error) => error.record(fields),
            Self::Bug(bug) | Self::StoreFailed(bug) => bug.record(fields),
            Self::Lock(error) => error.record(fields),
            Self::Disk(error) => fields.cause(error),
            Self::StatePersistence(cause)
            | Self::CheckpointFailed(cause)
            | Self::StatisticsFailed(cause)
            | Self::MemoryJudgingFailed(cause) => cause.record(fields),
            // What failed first, as in the kinds `database_failure` reads.
            Self::Rollback { operation, .. } | Self::StagingCleanup { operation, .. } => {
                operation.record(fields)
            }
            Self::FillFailed { source, .. } | Self::ConversionFailed { source, .. } => {
                source.record(fields)
            }
            Self::FileCleanup { write: Err(write), .. } => write.record(fields),
            Self::FileCleanup { write: Ok(()), failures } | Self::Closing { failures } => {
                if let Some(first) = failures.first() {
                    first.record(fields);
                }
            }
            _ => {
                if let Some(source) = self.source() {
                    fields.cause(source);
                }
            }
        }
    }
}

impl TypedError for coven::SyncError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::SyncError {
                Pending,
                Failed,
                Cleanup,
                NoStorage,
                StoreOwner,
                InvitationChanged,
                NotPending,
                ReloadPending,
                SnapshotPending,
                OperationData,
                SequenceExhausted,
                Storage,
                Database,
                SecureStorage,
                Crypto,
                Format,
                Key,
                KeyUnavailable,
                Rejected,
                CutOffRefused,
                Damaged,
                Removed,
                DeviceIdInUse,
                MemberKeysReplaced,
                UpdateRequired,
                Code,
                Shutdown,
                Bug,
                WorkerFailed,
            }
        ));
        match self {
            Self::Cleanup { operation, .. } => operation.record(fields),
            Self::Storage(error) => error.record(fields),
            Self::Database(error) => error.record(fields),
            Self::Bug(bug) | Self::WorkerFailed(bug) => bug.record(fields),
            Self::Failed { source, .. } => fields.cause(source.as_ref()),
            Self::OperationData(error) => fields.cause(error),
            Self::SecureStorage(error) => fields.cause(error),
            Self::Crypto(error) => fields.cause(error),
            Self::Format(error) => fields.cause(error),
            Self::Key(error) => fields.cause(error),
            _ => {
                if let Some(source) = self.source() {
                    fields.cause(source);
                }
            }
        }
    }
}

impl TypedError for coven::SyncFailure {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::SyncFailure {
                UpdateRequired,
                Removed,
                DeviceIdInUse,
                MemberKeysReplaced,
                Storage,
                Operation,
                Audience,
                Other,
            }
        ));
        match self {
            // `source` would give the `Arc`, which `cause` can't name.
            Self::Storage(error) => error.record(fields),
            Self::Other(error) => fields.cause(error.as_ref()),
            Self::UpdateRequired(_)
            | Self::Removed(_)
            | Self::DeviceIdInUse(_)
            | Self::MemberKeysReplaced { .. }
            | Self::Operation(_)
            | Self::Audience(_) => {}
        }
    }
}

impl TypedError for coven::FileReadError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::FileReadError {
                UpdateRequired,
                NoStorage,
                Missing,
                OriginalUnavailable,
                DeviceOnly,
                UserFileMissing,
                UserFileChanged,
                Integrity,
                RangeOutOfBounds,
                Database,
                Disk,
                Lock,
                Storage,
                Sync,
                Bug,
            }
        ));
        match self {
            Self::Database(error) => error.record(fields),
            Self::Disk(error) => fields.cause(error),
            Self::Lock(error) => error.record(fields),
            Self::Storage(error) => error.record(fields),
            Self::Sync(error) => error.record(fields),
            Self::Bug(bug) => bug.record(fields),
            Self::Integrity { cause: Some(cause), .. } => fields.cause(cause.as_ref()),
            Self::UpdateRequired(_)
            | Self::NoStorage
            | Self::Missing { .. }
            | Self::OriginalUnavailable { .. }
            | Self::DeviceOnly { .. }
            | Self::UserFileMissing { .. }
            | Self::UserFileChanged { .. }
            | Self::Integrity { cause: None, .. }
            | Self::RangeOutOfBounds { .. } => {}
        }
    }
}

impl TypedError for coven::StorageError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::StorageError { Failure, Caused, Provider, Cleanup, Bug }
        ));
        match self {
            Self::Failure(failure) => fields.kind(storage_failure_kind(failure)),
            Self::Caused { failure, source } | Self::Provider { failure, source, .. } => {
                fields.kind(storage_failure_kind(failure));
                fields.cause(source.as_ref());
            }
            Self::Cleanup { operation, .. } => operation.record(fields),
            Self::Bug(bug) => bug.record(fields),
        }
    }
}

/// What the provider's answer meant.
fn storage_failure_kind(failure: &coven::StorageFailure) -> ErrorKind {
    error_kind!(
        failure,
        coven::StorageFailure {
            ProviderUnavailable,
            AccessNotRegistered,
            AccessNotGranted,
            DropboxAppFolderNotShareable,
            ComputerNotReached,
            ComputerUnavailable,
            AnotherStore,
            Stopped,
            NotAdmitted,
            InviteEnded,
            Original,
            CatchUpRequired,
            Network,
            Corrupted,
            Authentication,
            PermissionDenied,
            NotFound,
            AlreadyExists,
            Conflict,
            ContainerNotFound,
            RegionMismatch,
            StoreExists,
            ClockSkew,
            OwnLocationRequired,
            QuotaExceeded,
            RateLimited,
            InvalidConfiguration,
            Refused,
            Protocol,
            InvalidPath,
            InvalidRange,
            NotStoreOwner,
            InviteeIsStoreOwner,
            SharingRefused,
            AccountIdUnavailable,
            InvitationMismatch,
            SessionMismatch,
            SessionExpired,
            InvalidPart,
            SingleRequestTooLarge,
            CopyTooLarge,
            Encoding,
            File,
            MemberKeysMissing,
            Bug,
        }
    )
}

impl TypedError for coven::StoreCreationError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::StoreCreationError {
                Directory,
                Store,
                DeviceLocked,
                Identity,
                Sync,
                Cleanup,
                PublishedButNotSynced,
                Shutdown,
                Bug,
            }
        ));
        match self {
            Self::Directory(error) => fields.cause(error),
            Self::Store(error) => error.record(fields),
            Self::Identity(error) => fields.cause(error),
            Self::Sync(error) => error.record(fields),
            Self::Cleanup { operation, .. } => operation.record(fields),
            Self::PublishedButNotSynced { source, .. } => source.record(fields),
            Self::Bug(bug) => bug.record(fields),
            Self::DeviceLocked { .. } | Self::Shutdown(_) => {}
        }
    }
}

impl TypedError for coven::StoreLockError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::StoreLockError {
                AlreadyOpen,
                BootstrapPending,
                ReplacementUnfinished,
                DeletionUnfinished,
                WrongDirectory,
                File,
                Bug,
            }
        ));
        match self {
            Self::File(error) => fields.cause(error),
            Self::Bug(bug) => bug.record(fields),
            Self::AlreadyOpen(_)
            | Self::BootstrapPending(_)
            | Self::ReplacementUnfinished { .. }
            | Self::DeletionUnfinished(_)
            | Self::WrongDirectory(_) => {}
        }
    }
}

impl TypedError for coven::DeviceOnlyError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            coven::DeviceOnlyError {
                RepeatedFile,
                Path,
                Database,
                Download,
                Disk,
                Cancelled,
                Cleanup,
                Bug,
            }
        ));
        match self {
            Self::Path(error) => fields.cause(error),
            Self::Database(error) => error.record(fields),
            Self::Download { error, .. } => error.record(fields),
            Self::Disk(error) => fields.cause(error),
            Self::Cleanup { error, .. } => error.record(fields),
            Self::Bug(bug) => bug.record(fields),
            Self::RepeatedFile { .. } | Self::Cancelled => {}
        }
    }
}

impl<R: TypedError> TypedError for bae_store::WriteError<R> {
    fn record(&self, fields: &mut ErrorFields) {
        match self {
            Self::Database(error) => {
                fields.kind(error_kind!(name bae_store::WriteError::Database));
                error.record(fields);
            }
            Self::Refused(refusal) => {
                fields.kind(error_kind!(name bae_store::WriteError::Refused));
                refusal.record(fields);
            }
            Self::Rollback { operation, .. } => {
                fields.kind(error_kind!(name bae_store::WriteError::Rollback));
                operation.record(fields);
            }
            Self::FileCleanup { write, .. } => {
                fields.kind(error_kind!(name bae_store::WriteError::FileCleanup));
                write.record(fields);
            }
        }
    }
}

crate::kind_only_error!(name bae_util::name_key::InvalidLanguage);

impl TypedError for bae_util::worker_thread::WorkerEnd {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, bae_util::worker_thread::WorkerEnd { Returned, Panicked }));
        match self {
            Self::Panicked(bug) => bug.record(fields),
            Self::Returned => {}
        }
    }
}

impl TypedError for bae_util::name_key::TagListError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, bae_util::name_key::TagListError { Invalid, Repeated }));
        match self {
            Self::Invalid(error) => error.record(fields),
            Self::Repeated(_) => {}
        }
    }
}

crate::kind_only_error!(bae_types::edit_validation::EditValidationError {
    EmptyAlbumTitle,
    NoAlbumPerson,
    EmptyPersonName,
    InvalidYear,
});

impl TypedError for bae_store::DbError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            bae_store::DbError {
                Io,
                FileRead,
                Sqlite,
                Coven,
                Creation,
                Unreadable,
                UnreadableJson,
                Bug,
                ReportedInvariant,
                Encode,
                OutOfRange,
                StoredPath,
                EntryCancelled,
                Rollback,
                FileCleanup,
            }
        ));
        match self {
            Self::Io(error) => error.record(fields),
            Self::FileRead(error) => error.record(fields),
            Self::Sqlite(error) => error.record(fields),
            Self::Coven(error) => error.record(fields),
            Self::Creation(error) => error.record(fields),
            Self::Bug { bug, .. } | Self::ReportedInvariant { bug, .. } => bug.record(fields),
            Self::Rollback { operation, .. } => operation.record(fields),
            Self::FileCleanup { write, .. } => write.record(fields),
            Self::Unreadable { .. }
            | Self::UnreadableJson { .. }
            | Self::Encode { .. }
            | Self::OutOfRange { .. }
            | Self::StoredPath(_)
            | Self::EntryCancelled { .. } => {}
        }
    }
}
