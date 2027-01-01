import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("SyncStatusStore")

@Observable
public final class SyncStatusStore {
    public private(set) var snapshot: BridgeSyncStatusSnapshot?
    /// Why the sync status couldn't be read, until the next read succeeds.
    public private(set) var readError: DisplayError?
    public init(snapshot: BridgeSyncStatusSnapshot? = nil) {
        self.snapshot = snapshot
    }
    /// What the Sync page's top block shows: nothing until the status is
    /// first read, and nothing after a read failed, which the page says in
    /// its own words.
    public var shown: BridgeSyncShown? {
        readError == nil ? snapshot?.shown : nil
    }
    /// Whether the status couldn't be read, until a read succeeds.
    public var unreadable: Bool { readError != nil }
    public func apply(_ snapshot: BridgeSyncStatusSnapshot) {
        self.snapshot = snapshot
        readError = nil
    }
    public func fail(_ error: any Error) {
        readError = logger.failure("the sync status read failed", error)
    }
}

#if DEBUG
    extension BridgeSyncShown {
        /// A library in sync.
        public static let fixtureSynced = BridgeSyncShown(
            status: BridgeMessage(key: "core.sync.synced", args: []),
            shortStatus: BridgeMessage(key: "core.sync.synced", args: []),
            tone: .success,
            cause: nil,
            fix: nil,
            lastSynced: nil
        )

        /// A library with no storage set up.
        public static let fixtureNotSynced = BridgeSyncShown(
            status: BridgeMessage(key: "core.sync.status.not_synced", args: []),
            shortStatus: BridgeMessage(
                key: "core.sync.status.not_synced",
                args: []
            ),
            tone: .neutral,
            cause: nil,
            fix: nil,
            lastSynced: nil
        )

        /// A library whose storage this device can't reach.
        public static let fixtureOffline = BridgeSyncShown(
            status: BridgeMessage(key: "core.sync.offline", args: []),
            shortStatus: BridgeMessage(key: "core.sync.offline", args: []),
            tone: .warning,
            cause: nil,
            fix: nil,
            lastSynced: Date(timeIntervalSinceNow: -2 * 3_600)
        )
    }
#endif
