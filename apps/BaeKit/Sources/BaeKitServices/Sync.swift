import BaeKit
import Foundation

public final class Sync: Sendable, Observable {
    /// Connect an S3 bucket as this library's storage, registering this
    /// device under its name, each step written into the setup's stream.
    public let saveSyncConfig:
        @Sendable (BridgeSaveSyncConfig, BridgeStorageSetupRun) async throws ->
            BridgeStorageSetup
    /// Check a new S3 key, its id then its secret, with the library's S3
    /// storage and, once the check passes, use it in place of the one the
    /// library records for this person. The cancellation stops the check;
    /// once it passed, the call finishes.
    public let useAccessKey:
        @Sendable (String, String, BridgeCancellation) async throws ->
            BridgeAccessKeyOutcome
    /// A new storage setup to follow, for the view that shows the setup.
    public let followStorageSetup:
        @MainActor @Sendable () -> StorageSetupFollowing
    /// Cancel the running storage setup. Before its point of no return it
    /// is undone and its call throws `BridgeError.Cancelled`; past it, it
    /// finishes, and Cancel no longer applies.
    public let cancelStorageSetup: @Sendable () -> BridgeSetupCancellation
    /// Dismiss the storage setup the sync status shows ended undone, by its
    /// operation.
    public let dismissUndoneStorageSetup: @Sendable (Int64) async throws -> Void
    public let generateRestoreCode:
        @Sendable () async throws -> BridgeRestoreCodeShare
    /// Add Device's pairing calls; its status is followed through
    /// `MembershipStore.followAddDevice`.
    public let addDevice: AddDeviceCalls
    public let removeMember: @Sendable (String) async throws -> Void
    public let removeDevice:
        @Sendable (UInt64) async throws -> BridgeDeviceRemoval
    /// The person did the provider step for a device they removed: nothing
    /// it sent can land any more.
    public let confirmDeviceCutOff:
        @Sendable (UInt64) async throws -> BridgeDeviceCutOff
    public let setMemberRole:
        @Sendable (String, BridgeMemberRole) async throws -> Void
    /// Dismiss a finished admin change by its operation.
    public let acknowledgeAdminChange: @Sendable (Int64) async throws -> Void
    /// Dismiss an invite a sharing refusal ended, by its operation.
    public let dismissRefusedInvite: @Sendable (Int64) async throws -> Void
    /// Invite a person in the role chosen, with the access they reach storage
    /// with, for the lifetime chosen; answers the new invite's id, which the
    /// open invites list from its write on. The person types their own name
    /// when they join.
    public let inviteMember:
        @Sendable (BridgeMemberRole, BridgeInviteAccess, BridgeInviteLifetime)
            async throws -> String
    public let approveJoinRequest:
        @Sendable (BridgeJoinRequest) async throws -> Void
    public let declineJoinRequest:
        @Sendable (BridgeJoinRequest) async throws -> Void
    public let cancelInvite: @Sendable (String) async throws -> Void
    public let setHistorySharing:
        @Sendable (BridgeHistorySharing) async throws -> Void
    /// Rename this device's person's profile, which everyone in the library
    /// sees.
    public let renameProfile: @Sendable (String) async throws -> Void
    /// Set this device's person's avatar to the image in the bytes, or clear
    /// it with nil. Everyone in the library sees the new avatar.
    public let setAvatar: @Sendable (Data?) async throws -> Void
    /// Picture writes sent through this run one at a time, so the person's
    /// later choice is the one that stays: core does not keep their order.
    public let pictureWrites = SerialCommands()
    public let retryOutbox: @Sendable () async throws -> Void
    public let renameLibrary: @Sendable (String) async throws -> Void
    public let cancelReleaseTransition: @Sendable (String) async throws -> Void
    public let setSyncPaused: @Sendable (Bool) async throws -> Void
    public let reconnectSync: @Sendable () async throws -> Void
    public let setMaxConcurrentUploads: @Sendable (UInt32) async throws -> Void
    /// The requests that ask sync to run now, none of which waits for it.
    public let nudges: SyncNudges

    public init(
        saveSyncConfig:
            @escaping @Sendable (BridgeSaveSyncConfig, BridgeStorageSetupRun)
            async throws -> BridgeStorageSetup = { _, _ in
                throw StubError.notImplemented
            },
        useAccessKey:
            @escaping @Sendable (String, String, BridgeCancellation)
            async throws -> BridgeAccessKeyOutcome = { _, _, _ in
                throw StubError.notImplemented
            },
        followStorageSetup:
            @escaping @MainActor @Sendable () -> StorageSetupFollowing = {
                preconditionFailure("this Sync sets no storage up")
            },
        cancelStorageSetup:
            @escaping @Sendable () -> BridgeSetupCancellation = {
                .noSetup
            },
        dismissUndoneStorageSetup:
            @escaping @Sendable (Int64) async throws -> Void = { _ in
                throw StubError.notImplemented
            },
        generateRestoreCode:
            @escaping @Sendable () async throws -> BridgeRestoreCodeShare = {
                throw StubError.notImplemented
            },
        addDevice: AddDeviceCalls = AddDeviceCalls(),
        removeMember: @escaping @Sendable (String) async throws -> Void = { _ in
            throw StubError.notImplemented
        },
        removeDevice:
            @escaping @Sendable (UInt64) async throws -> BridgeDeviceRemoval =
            { _ in throw StubError.notImplemented },
        confirmDeviceCutOff:
            @escaping @Sendable (UInt64) async throws -> BridgeDeviceCutOff =
            { _ in throw StubError.notImplemented },
        setMemberRole:
            @escaping @Sendable (String, BridgeMemberRole) async throws -> Void =
            { _, _ in throw StubError.notImplemented },
        acknowledgeAdminChange:
            @escaping @Sendable (Int64) async throws -> Void =
            { _ in throw StubError.notImplemented },
        dismissRefusedInvite:
            @escaping @Sendable (Int64) async throws -> Void =
            { _ in throw StubError.notImplemented },
        inviteMember:
            @escaping @Sendable (
                BridgeMemberRole, BridgeInviteAccess, BridgeInviteLifetime
            ) async throws -> String = { _, _, _ in
                throw StubError.notImplemented
            },
        approveJoinRequest:
            @escaping @Sendable (BridgeJoinRequest) async throws -> Void = {
                _ in throw StubError.notImplemented
            },
        declineJoinRequest:
            @escaping @Sendable (BridgeJoinRequest) async throws -> Void = {
                _ in throw StubError.notImplemented
            },
        cancelInvite: @escaping @Sendable (String) async throws -> Void = { _ in
            throw StubError.notImplemented
        },
        setHistorySharing:
            @escaping @Sendable (BridgeHistorySharing) async throws -> Void = {
                _ in
                throw StubError.notImplemented
            },
        renameProfile: @escaping @Sendable (String) async throws -> Void = {
            _ in throw StubError.notImplemented
        },
        setAvatar: @escaping @Sendable (Data?) async throws -> Void = { _ in
            throw StubError.notImplemented
        },
        retryOutbox: @escaping @Sendable () async throws -> Void = {
            throw StubError.notImplemented
        },
        renameLibrary: @escaping @Sendable (String) async throws -> Void = {
            _ in throw StubError.notImplemented
        },
        cancelReleaseTransition:
            @escaping @Sendable (String) async throws -> Void = { _ in
                throw StubError.notImplemented
            },
        setSyncPaused: @escaping @Sendable (Bool) async throws -> Void = { _ in
            throw StubError.notImplemented
        },
        reconnectSync: @escaping @Sendable () async throws -> Void = {
            throw StubError.notImplemented
        },
        setMaxConcurrentUploads:
            @escaping @Sendable (UInt32) async throws -> Void = { _ in
                throw StubError.notImplemented
            },
        nudges: SyncNudges = SyncNudges()
    ) {
        self.saveSyncConfig = saveSyncConfig
        self.useAccessKey = useAccessKey
        self.followStorageSetup = followStorageSetup
        self.cancelStorageSetup = cancelStorageSetup
        self.dismissUndoneStorageSetup = dismissUndoneStorageSetup
        self.generateRestoreCode = generateRestoreCode
        self.addDevice = addDevice
        self.removeMember = removeMember
        self.removeDevice = removeDevice
        self.confirmDeviceCutOff = confirmDeviceCutOff
        self.setMemberRole = setMemberRole
        self.acknowledgeAdminChange = acknowledgeAdminChange
        self.dismissRefusedInvite = dismissRefusedInvite
        self.inviteMember = inviteMember
        self.approveJoinRequest = approveJoinRequest
        self.declineJoinRequest = declineJoinRequest
        self.cancelInvite = cancelInvite
        self.setHistorySharing = setHistorySharing
        self.renameProfile = renameProfile
        self.setAvatar = setAvatar
        self.retryOutbox = retryOutbox
        self.renameLibrary = renameLibrary
        self.cancelReleaseTransition = cancelReleaseTransition
        self.setSyncPaused = setSyncPaused
        self.reconnectSync = reconnectSync
        self.setMaxConcurrentUploads = setMaxConcurrentUploads
        self.nudges = nudges
    }

    /// Makes each storage setup the app follows.
    private static func following(
        _ sync: BridgeSync,
        _ bugReporter: any BridgeBugReporter
    ) -> @MainActor @Sendable () -> StorageSetupFollowing {
        { StorageSetupFollowing(sync: sync, bugReporter: bugReporter) }
    }

    /// The production wiring over the open library's handle; a storage
    /// setup's bugs go to `bugReporter`. It has one closure for each of the
    /// handle's calls, so it grows with them.
    public convenience init(
        handle: any AppHandleProtocol,
        bugReporter: any BridgeBugReporter
    ) {
        let settings = { @Sendable in handle.settings() }
        let sync = handle.sync()
        self.init(
            saveSyncConfig: Self.savingSyncConfig(sync),
            useAccessKey: Self.usingAccessKey(sync),
            followStorageSetup: Self.following(sync, bugReporter),
            cancelStorageSetup: { sync.cancelStorageSetup() },
            dismissUndoneStorageSetup: {
                try await sync.dismissUndoneStorageSetup(operation: $0)
            },
            generateRestoreCode: { try await settings().generateRestoreCode() },
            addDevice: AddDeviceCalls(handle: handle),
            removeMember: { try await settings().removeMember(member: $0) },
            removeDevice: { try await settings().removeDevice(device: $0) },
            confirmDeviceCutOff: {
                try await settings().confirmDeviceCutOff(device: $0)
            },
            setMemberRole: {
                try await settings().setMemberRole(member: $0, role: $1)
            },
            acknowledgeAdminChange: {
                try await settings().acknowledgeAdminChange(operation: $0)
            },
            dismissRefusedInvite: {
                try await settings().dismissRefusedInvite(operation: $0)
            },
            inviteMember: {
                try await settings()
                    .inviteMember(role: $0, access: $1, lifetime: $2)
            },
            approveJoinRequest: {
                try await settings().approveJoinRequest(request: $0)
            },
            declineJoinRequest: {
                try await settings().declineJoinRequest(request: $0)
            },
            cancelInvite: { try await settings().cancelInvite(invite: $0) },
            setHistorySharing: {
                try await settings().setHistorySharing(sharing: $0)
            },
            renameProfile: { try await settings().renameProfile(name: $0) },
            setAvatar: { try await settings().setAvatar(bytes: $0) },
            retryOutbox: { try await sync.retryOutbox() },
            renameLibrary: { try await settings().renameLibrary(name: $0) },
            cancelReleaseTransition: {
                try await sync.cancelReleaseTransition(releaseId: $0)
            },
            setSyncPaused: { try await sync.setSyncPaused(paused: $0) },
            reconnectSync: { try await sync.reconnectSync() },
            setMaxConcurrentUploads: {
                try await settings().setMaxConcurrentUploads(n: $0)
            },
            nudges: SyncNudges(handle: handle)
        )
    }

    #if DEBUG
        public static func stub() -> Sync { Sync() }
    #endif
}

/// The S3 storage's calls on the open library's sync object.
extension Sync {
    private static func savingSyncConfig(
        _ sync: BridgeSync
    )
        -> @Sendable (BridgeSaveSyncConfig, BridgeStorageSetupRun) async throws
        ->
        BridgeStorageSetup
    {
        { try await sync.saveSyncConfig(configData: $0, setup: $1) }
    }

    private static func usingAccessKey(
        _ sync: BridgeSync
    )
        -> @Sendable (String, String, BridgeCancellation) async throws ->
        BridgeAccessKeyOutcome
    {
        {
            try await sync.useAccessKey(
                accessKeyId: $0,
                secretAccessKey: $1,
                cancellation: $2
            )
        }
    }
}

/// The requests that ask sync to run now. Only the person's retry waits for
/// the pass it asks for; the sync status reports what the others did.
public struct SyncNudges: Sendable {
    /// Ask for a pass, leaving every backoff in place: bae's own triggers.
    public let triggerSync: @Sendable () -> Void
    /// The person asked to retry everything now: ends every ordinary backoff
    /// and syncs. Pulling to refresh calls it, and returns once the first
    /// pass after it ends, with what came of it.
    public let retryNow: @Sendable () async throws -> BridgeSyncRetryOutcome

    public init(
        triggerSync: @escaping @Sendable () -> Void = {},
        retryNow:
            @escaping @Sendable () async throws -> BridgeSyncRetryOutcome = {
                .synced
            }
    ) {
        self.triggerSync = triggerSync
        self.retryNow = retryNow
    }

    public init(handle: any AppHandleProtocol) {
        self.init(
            triggerSync: { handle.sync().triggerSync() },
            retryNow: { try await handle.sync().retryNow() }
        )
    }
}
