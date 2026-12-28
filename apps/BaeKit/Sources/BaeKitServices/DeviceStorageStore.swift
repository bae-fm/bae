import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("DeviceStorageStore")

/// What this device keeps for the open library, read while a screen shows it,
/// or why the read failed, which the screen shows in place with Retry; and
/// the three things that screen can do about it: clear the cache, set how
/// much audio the cache keeps, and delete the data a reset left behind,
/// whose failures go to `showError`. A deletion runs on as screens come and
/// go, so the store holds that it runs.
@MainActor
@Observable
public final class DeviceStorageStore {
    /// What the device keeps, or why it could not be read: loading before
    /// the first answer.
    public var measurement: SectionLoad<BridgeDeviceStorage> { read.state }

    /// What the device keeps, while a measurement is in hand.
    public var storage: BridgeDeviceStorage? { measurement.value }

    /// The size, in bytes, of the data from before a reset that a running
    /// deletion was confirmed for; nil while none runs.
    public private(set) var deletingBeforeReset: UInt64?

    /// How far the running deletion has got, empty until it has counted its
    /// files, for the ring that shows it.
    @ObservationIgnored
    public let deletionShare: LatestSource<Double>
    /// The feed of `deletionShare`, nil for a shot's, which nothing feeds.
    @ObservationIgnored
    private let deletionFeed: LatestFeed?

    @ObservationIgnored
    private let subscribe: @MainActor () -> PulledValues<BridgeDeviceStorage>
    @ObservationIgnored
    private let clear: @Sendable () async throws -> Void
    @ObservationIgnored
    private let limit: @Sendable (BridgeCacheLimitChoice) async throws -> Void
    @ObservationIgnored
    private let deleteBeforeReset: @Sendable () async throws -> Void
    /// Where a failed command is shown.
    @ObservationIgnored
    private let showError: @MainActor (any Error) -> Void
    /// Where a bug the store finds is reported.
    @ObservationIgnored
    private let bugReporter: BugReports
    /// How many screens follow the storage now.
    @ObservationIgnored
    private var followers = 0
    /// The read the followers share, which runs while any follows.
    private let read = SettingsRead<BridgeDeviceStorage>("device storage")

    public convenience init(
        handle: AppHandle,
        unanswered: UnansweredCount?,
        bugReporter: BugReports,
        showError: @escaping @MainActor (any Error) -> Void
    ) {
        let shares = LatestStream<Double>.beforeResetDeletion()
        self.init(
            deletionShare: shares,
            deletionFeed: shares.feedBeforeResetDeletion(
                from: handle.settings(),
                bugReporter: bugReporter
            ),
            subscribe: {
                PulledValues(
                    handle.settings().subscribeDeviceStorage(),
                    unanswered: unanswered
                )
            },
            clearCache: { try await handle.settings().clearCache() },
            setCacheLimit: {
                try await handle.settings().setCacheLimit(choice: $0)
            },
            deleteDataFromBeforeReset: {
                try await handle.settings().deleteDataFromBeforeReset()
            },
            bugReporter: bugReporter,
            showError: showError
        )
    }

    public init(
        deletionShare: LatestStream<Double>,
        deletionFeed: LatestFeed?,
        subscribe: @escaping @MainActor () -> PulledValues<BridgeDeviceStorage>,
        clearCache: @escaping @Sendable () async throws -> Void,
        setCacheLimit:
            @escaping @Sendable (BridgeCacheLimitChoice) async throws -> Void,
        deleteDataFromBeforeReset: @escaping @Sendable () async throws -> Void,
        bugReporter: BugReports,
        showError: @escaping @MainActor (any Error) -> Void
    ) {
        self.deletionShare = deletionShare.only
        self.deletionFeed = deletionFeed
        self.subscribe = subscribe
        clear = clearCache
        limit = setCacheLimit
        deleteBeforeReset = deleteDataFromBeforeReset
        self.bugReporter = bugReporter
        self.showError = showError
    }

    /// Follow the storage until the calling task is cancelled: a screen runs
    /// it while it shows the storage, and the screens that follow at once
    /// share one read.
    public func follow() async {
        followers += 1
        if followers == 1 { read.start(subscribe) }
        // Held until the task is cancelled, which ends the stream's wait.
        let (cancelled, holding) = AsyncStream.makeStream(of: Never.self)
        for await _ in cancelled {}
        holding.finish()
        followers -= 1
        if followers == 0 { read.stop() }
    }

    /// Read again after a failure, while a screen follows the storage.
    public func retry() {
        read.retry(reportingTo: bugReporter)
    }

    /// Remove the cached tracks, covers and pictures; pinned releases stay.
    public func clearCache() async {
        await run("clear the cache", clear)
    }

    /// Keep at most `choice` of cached audio, removing the least recently
    /// played beyond it.
    public func setCacheLimit(_ choice: BridgeCacheLimitChoice) async {
        await run("set the cache limit") { [limit] in try await limit(choice) }
    }

    /// Remove what Reset from cloud left on this device, which takes `size`
    /// bytes. `deletingBeforeReset` says it runs until this returns.
    public func deleteDataFromBeforeReset(size: UInt64) async {
        deletingBeforeReset = size
        await run("delete the data from before the reset", deleteBeforeReset)
        deletingBeforeReset = nil
    }

    private func run(
        _ what: String,
        _ command: @Sendable () async throws -> Void
    ) async {
        do {
            try await command()
        }
        catch {
            logger.failure("failed to \(what)", error)
            showError(error)
        }
    }

    #if DEBUG
        /// A store whose value is `storage` once a screen follows it, for
        /// shots; its commands do nothing. `deleting` is a deletion that
        /// runs: the size it was confirmed for and the share it has deleted.
        public static func staging(
            _ storage: BridgeDeviceStorage,
            deleting: (size: UInt64, share: Double)? = nil
        ) -> DeviceStorageStore {
            let store = DeviceStorageStore(
                deletionShare: .beforeResetDeletion(holding: deleting?.share),
                deletionFeed: nil,
                subscribe: {
                    PulledValues(FixedDeviceStorage(storage), unanswered: nil)
                },
                clearCache: {},
                setCacheLimit: { _ in },
                deleteDataFromBeforeReset: {},
                bugReporter: BugReports(CoreBugReporter()),
                showError: { _ in }
            )
            if let deleting { store.showDeleting(size: deleting.size) }
            return store
        }

        /// Show a deletion confirmed for `size` bytes as running, for a
        /// shot, which runs none.
        public func showDeleting(size: UInt64) {
            deletingBeforeReset = size
        }
    #endif
}

#if DEBUG
    /// A value that answers once and then waits until cancelled.
    private final class FixedDeviceStorage: PulledSubscription,
        @unchecked Sendable
    {
        private let lock = NSLock()
        private var answered = false
        private let storage: BridgeDeviceStorage
        private var waiter: CheckedContinuation<BridgeDeviceStorage, any Error>?

        init(_ storage: BridgeDeviceStorage) { self.storage = storage }

        func next() async throws -> BridgeDeviceStorage {
            let first = lock.withLock {
                defer { answered = true }
                return !answered
            }
            if first { return storage }
            return try await withCheckedThrowingContinuation { continuation in
                lock.withLock { waiter = continuation }
            }
        }

        func cancel() async throws {
            let waiter = lock.withLock {
                defer { self.waiter = nil }
                return self.waiter
            }
            waiter?.resume(throwing: BridgeError.Cancelled)
        }
    }
#endif
