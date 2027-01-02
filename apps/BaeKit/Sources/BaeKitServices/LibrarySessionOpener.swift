import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import OSLog

private let logger = Logger.bae("LibrarySessionOpener")

public protocol LibrarySessionHandle: AnyObject, Sendable {
    func settings() -> BridgeSettings
    func getUploadsPaused() async throws -> Bool
    func closeLibrary(closing: BridgeLibraryClosing?) throws
}

extension AppHandle: LibrarySessionHandle {
    public func getUploadsPaused() async throws -> Bool {
        try await sync().getUploadsPaused()
    }
}

public struct LibrarySessionSeed: Sendable {
    public let uploadsPaused: Bool
    /// How the library saves, which the saving store starts with.
    public let saving: BridgeSaving
    /// The storage the library records, which the recorded-storage store
    /// starts with.
    public let recordedStorage: BridgeRecordedStorage

    public init(
        uploadsPaused: Bool,
        saving: BridgeSaving,
        recordedStorage: BridgeRecordedStorage
    ) {
        self.uploadsPaused = uploadsPaused
        self.saving = saving
        self.recordedStorage = recordedStorage
    }

    static func read(from handle: some LibrarySessionHandle) async throws
        -> Self
    {
        let uploadsPaused = try await handle.getUploadsPaused()
        let saving = try await handle.settings().getSaving()
        let recordedStorage = try await handle.settings().getRecordedStorage()
        return Self(
            uploadsPaused: uploadsPaused,
            saving: saving,
            recordedStorage: recordedStorage
        )
    }
}

/// Opens a library and the session over it, one at a time: a newer open
/// cancels the one before it. Core opens the library, and the opener reads
/// what the session starts with.
@MainActor
public final class LibrarySessionOpener<
    Handle: LibrarySessionHandle,
    Service: AppService
> {
    public enum Outcome {
        /// The library opened. `warning` is what failed once a reset, a
        /// restore or a join had put the library in place.
        case opened(Service, warning: BridgeError?)
        case keychainLocked
        case superseded
        /// Why the open failed. `cleanup` is why closing the library that the
        /// open had acquired failed as well.
        case failed(Error, cleanup: Error?)
    }

    private let makeService:
        @MainActor (Handle, BridgeConfig, LibrarySessionSeed) -> Service
    private let slot = CancellableTaskSlot()
    /// What the call under way is followed through, which a newer open and a
    /// cancel stop, so that the app hears no more of its work.
    private var loading: LibraryLoading?

    public init(
        makeService:
            @escaping @MainActor (Handle, BridgeConfig, LibrarySessionSeed) ->
            Service
    ) {
        self.makeService = makeService
    }

    /// Open the library that `acquire` gives, with the warning it gives.
    public func open(
        _ acquire:
            @escaping @Sendable () async throws -> (
                library: Handle, warning: BridgeError?
            ),
        onOutcome: @escaping @MainActor (Outcome) -> Void
    ) {
        open(following: nil, acquire, onOutcome: onOutcome)
    }

    private func open(
        following loading: LibraryLoading?,
        _ acquire:
            @escaping @Sendable () async throws -> (
                library: Handle, warning: BridgeError?
            ),
        onOutcome: @escaping @MainActor (Outcome) -> Void
    ) {
        replace(following: loading) {
            let outcome: Outcome
            do {
                let acquired = try await acquire()
                outcome = await self.session(
                    over: acquired.library,
                    warning: acquired.warning
                )
            }
            catch {
                outcome = Self.stopped(by: error)
            }
            loading?.stop()
            onOutcome(outcome)
        }
    }

    /// Give up the open under way, and the restore or the sign-in that core
    /// runs for it.
    public func cancel() {
        loading?.cancel()
        leave()
    }

    /// Stop waiting for the open under way, as the app quits. Core hears no
    /// cancel, which would give up a restore that it finishes: the restore
    /// stays for the next start. An app that stays open calls `cancel`.
    public func leave() {
        loading?.stop()
        slot.cancel()
    }

    /// Run `work`, which the app follows through `loading`, in place of the
    /// open under way.
    private func replace(
        following loading: LibraryLoading?,
        _ work: @escaping @MainActor () async -> Void
    ) {
        self.loading?.cancel()
        self.loading?.stop()
        self.loading = loading
        // The open is no part of a command that asks for it: the loading
        // screen shows it, and what it starts goes on after that command.
        UnansweredCommand.apart { slot.replace(work) }
    }

    /// The session over `handle`, or its library closed when none came of it.
    private func session(over handle: Handle, warning: BridgeError?) async
        -> Outcome
    {
        do {
            try Task.checkCancellation()
            let seed = try await LibrarySessionSeed.read(from: handle)
            let config = try await handle.settings().getConfig()
            try Task.checkCancellation()
            return .opened(
                makeService(handle, config, seed),
                warning: warning
            )
        }
        catch is CancellationError {
            _ = await Self.close(handle)
            return .superseded
        }
        catch {
            logger.failure("Failed to seed library", error)
            let cleanup = await Self.close(handle)
            return Task.isCancelled
                ? .superseded : .failed(error, cleanup: cleanup)
        }
    }

    /// What the open that `error` stopped came to.
    private static func stopped(by error: any Error) -> Outcome {
        if error is CancellationError { return .superseded }
        if Task.isCancelled {
            // Before the locked keychain: a newer open reads the keychain
            // itself.
            logger.failure(
                "Failed to open a library whose open was cancelled",
                error
            )
            return .superseded
        }
        // Core fails every open, by id or of what a create, restore or reset
        // returned, this way while the keychain is locked; the app opens the
        // library again once the person unlocks it.
        if case BridgeOpenError.KeychainLocked = error {
            return .keychainLocked
        }
        return .failed(error, cleanup: nil)
    }

    /// Close the library of an open that makes no service, and give why the
    /// close failed, none when it succeeded.
    private static func close(_ handle: Handle) async -> Error? {
        do {
            try await DetachedWork.run {
                try handle.closeLibrary(closing: nil)
            }
            return nil
        }
        catch {
            logger.failure(
                "Could not close the library that did not open",
                error
            )
            return error
        }
    }
}

/// One call of the process's host that starts the app or opens a library, as
/// the app follows it.
public struct LibraryHostCall: Sendable {
    let host: BridgeHost
    /// Whether the library that the call opens restores its playback.
    let restorePlayback: Bool
    /// What the call is followed through.
    public let loading: LibraryLoading
    /// Hears which work the call runs, the first at once, until the call ends.
    /// The app shows the screen of that work.
    let onWork: @MainActor @Sendable (BridgeStartWork) -> Void

    public init(
        host: BridgeHost,
        restorePlayback: Bool,
        loading: LibraryLoading,
        onWork: @escaping @MainActor @Sendable (BridgeStartWork) -> Void
    ) {
        self.host = host
        self.restorePlayback = restorePlayback
        self.loading = loading
        self.onWork = onWork
    }
}

// The calls of the process's host.
extension LibrarySessionOpener where Handle == AppHandle {
    /// Start the app: core finds this device's libraries and opens the first.
    public func start(
        through call: LibraryHostCall,
        onStarted: @escaping @MainActor (LibraryStartup<Outcome>) -> Void
    ) {
        let loading = call.loading
        loading.follow(from: .findingLibraries, onWork: call.onWork)
        replace(following: loading) {
            // In a task of its own, which a newer open doesn't cancel: no later
            // start finds the stopped removal that this answer tells of.
            let starting = Task {
                try await call.host.startApp(
                    restorePlayback: call.restorePlayback,
                    loading: loading.loading,
                    cancellation: loading.cancellation
                )
            }
            let started: LibraryStartup<Outcome>
            do {
                let startup = try await starting.value
                started = LibraryStartup(
                    answer: await self.answer(startup.answer),
                    notRemoved: startup.notRemoved
                )
            }
            catch {
                started = LibraryStartup(
                    answer: Self.notFound(error),
                    notRemoved: nil
                )
            }
            loading.stop()
            onStarted(started)
        }
    }

    private func answer(_ answer: BridgeStartupAnswer) async
        -> LibraryStartup<Outcome>.Answer
    {
        switch answer {
        case .removalUnfinished(let removal):
            // The next start finds it again.
            return Task.isCancelled ? .superseded : .removalUnfinished(removal)
        case .librariesNotFound(let error):
            return Self.notFound(error)
        case .noLibrary:
            return Task.isCancelled ? .superseded : .noLibrary
        case .unreadable(let libraryId, let error):
            if Task.isCancelled {
                logger.failure("\(libraryId) can't be read", error)
                return .superseded
            }
            return .unreadable(libraryId: libraryId, error)
        case .opened(let libraryId, let opened):
            return Self.opened(
                libraryId,
                await session(over: opened.library, warning: opened.warning)
            )
        case .notOpened(let libraryId, let error):
            return Self.opened(libraryId, Self.stopped(by: error))
        }
    }

    /// The answer of a start whose open of the first library came to
    /// `outcome`.
    private static func opened(_ libraryId: String, _ outcome: Outcome)
        -> LibraryStartup<Outcome>.Answer
    {
        if case .superseded = outcome { return .superseded }
        return .library(libraryId: libraryId, outcome)
    }

    /// The answer of a start that `error` stopped as it looked for the
    /// libraries.
    private static func notFound(_ error: any Error)
        -> LibraryStartup<Outcome>.Answer
    {
        guard Task.isCancelled else { return .librariesNotFound(error) }
        logger.failure(
            "Failed to find the libraries for a start that a newer open replaced",
            error
        )
        return .superseded
    }

    /// Open the library `libraryId`, whose unfinished reset or restore core
    /// finishes first.
    public func open(
        libraryId: String,
        through call: LibraryHostCall,
        onOutcome: @escaping @MainActor (Outcome) -> Void
    ) {
        open(from: .opening, through: call, onOutcome: onOutcome) {
            try await call.host.openLibrary(
                libraryId: libraryId,
                restorePlayback: call.restorePlayback,
                loading: call.loading.loading,
                cancellation: call.loading.cancellation
            )
        }
    }

    /// Sign in to the library's provider again, finish the reset of
    /// `libraryId` through that sign-in, which loads the library `from` where
    /// it is stored, and open the library.
    public func finishResetSignedIn(
        libraryId: String,
        from: BridgeStoredAt,
        through call: LibraryHostCall,
        onOutcome: @escaping @MainActor (Outcome) -> Void
    ) {
        open(
            from: .finishingReset(from: from),
            through: call,
            onOutcome: onOutcome
        ) {
            try await call.host.finishResetSignedIn(
                libraryId: libraryId,
                restorePlayback: call.restorePlayback,
                loading: call.loading.loading,
                cancellation: call.loading.cancellation
            )
        }
    }

    private func open(
        from first: BridgeStartWork,
        through call: LibraryHostCall,
        onOutcome: @escaping @MainActor (Outcome) -> Void,
        _ acquire: @escaping @Sendable () async throws -> BridgeOpened
    ) {
        call.loading.follow(from: first, onWork: call.onWork)
        open(
            following: call.loading,
            {
                let opened = try await acquire()
                return (opened.library, opened.warning)
            },
            onOutcome: onOutcome
        )
    }

    /// Open the store that a create, a restore, a join or a reset returned,
    /// with the `warning` it reported.
    public func open(
        _ library: OpenedLibrary,
        warning: BridgeError?,
        restorePlayback: Bool,
        onOutcome: @escaping @MainActor (Outcome) -> Void
    ) {
        open(
            {
                let handle = try await DetachedWork.run {
                    try library.open(restorePlayback: restorePlayback)
                }
                return (handle, warning)
            },
            onOutcome: onOutcome
        )
    }
}
