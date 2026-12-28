import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Observation
import os.log

private let logger = Logger.bae("LibraryRemovals")

/// Removing libraries from this device, what a removal would lose for the
/// person to confirm first, and a removal that left the store but not this
/// device's files for it. Core reads that last one from disk, so it
/// shows again after the app restarts. Process-wide, so the screens that list
/// libraries share its one removal at a time: the start of a removal ends a
/// count under way with the question that follows it, and a count waits for
/// a finishing that runs.
@MainActor
@Observable
public final class LibraryRemovals {
    /// The removal running from where libraries are listed, with its steps.
    public private(set) var removing: RunningRemoval?
    /// A count or removal is using a closed library, or removals that left
    /// files are finishing, which lets no other removal start.
    public var isBusy: Bool {
        counting != nil || removing != nil || isRetrying
    }

    private var counting: (libraryId: String, progress: LibraryOpenProgress)?
    /// The one count under way, and the question that follows it.
    @ObservationIgnored
    private let countAndQuestion = CancellableTaskSlot()

    /// The operation's step sources for one library row.
    public func progress(for libraryId: String) -> LibraryRemovalProgress? {
        if let removing, removing.libraryId == libraryId {
            return .removing(removing.sources)
        }
        return counting.flatMap {
            $0.libraryId == libraryId ? .counting($0.progress.steps) : nil
        }
    }
    /// A removal that left the store but not this device's files for it.
    /// A removal that stopped before the store was deleted shows only its
    /// `unfinishedError`: the library is still here, with nothing to finish.
    public private(set) var unfinished: BridgeUnfinishedRemoval?
    /// Why `unfinished` stopped, why reading it at launch failed, or why
    /// finishing it failed.
    public private(set) var unfinishedError: DisplayError?
    /// Whether the person closed the dialog that says `unfinishedError`,
    /// which a new reason opens again.
    public private(set) var unfinishedDismissed = false
    /// The last removal started from where libraries are listed that failed,
    /// for the person to retry or drop.
    public private(set) var failed: FailedRemoval?
    /// Finishing unfinished removals, with its steps; nil while it doesn't
    /// run.
    public private(set) var finishing: LibrarySetupSteps?
    public var isRetrying: Bool { finishing != nil }

    /// A new open of a closed library, whose steps the open's view draws.
    @ObservationIgnored
    private let makeOpenProgress: @Sendable () -> LibraryOpenProgress
    /// A new removal's steps, which the removed library's row draws.
    @ObservationIgnored
    private let makeRemovalSteps: @Sendable () -> LibraryClosingSteps
    /// A new finishing of unfinished removals, whose steps the failure's
    /// notice draws.
    @ObservationIgnored
    private let makeFinishingSteps: @Sendable () -> LibrarySetupSteps
    @ObservationIgnored
    private let unsentOfClosed:
        @Sendable (String, BridgeLibraryOpening) async throws -> Bool
    @ObservationIgnored
    private let removeClosed:
        @Sendable (String, BridgeLibraryOpening, BridgeLibraryClosing)
            async throws -> BridgeLibraryRemoval
    @ObservationIgnored
    private let removeUnopenable:
        @Sendable (String, BridgeLibraryClosing) async throws ->
            BridgeLibraryRemoval
    @ObservationIgnored
    private let finishDeletion:
        @Sendable (String, BridgeLibraryClosing) async throws ->
            BridgeLibraryRemoval
    @ObservationIgnored
    private let findUnfinished:
        @Sendable () async throws -> BridgeUnfinishedRemoval?
    @ObservationIgnored
    private let finishUnfinished:
        @Sendable (BridgeLibrarySetup) async throws -> BridgeLibraryRemoval
    @ObservationIgnored
    private var task: Task<Void, Never>?
    /// Where each removal, and each read of what one loses, counts.
    @ObservationIgnored
    public let unanswered: UnansweredCount?

    /// `unsentOfClosed` and `removeClosed` open the library, writing the
    /// open's steps into the opening's stream; `removeClosed`,
    /// `removeUnopenable` and `finishDeletion` write the removal's steps into
    /// the closing's, and `finishUnfinished` how many removals it finished
    /// into the setup's.
    public init(
        makeOpenProgress: @escaping @Sendable () -> LibraryOpenProgress,
        makeRemovalSteps: @escaping @Sendable () -> LibraryClosingSteps,
        makeFinishingSteps: @escaping @Sendable () -> LibrarySetupSteps,
        unsentOfClosed:
            @escaping @Sendable (String, BridgeLibraryOpening) async throws
            -> Bool,
        removeClosed:
            @escaping @Sendable (
                String, BridgeLibraryOpening, BridgeLibraryClosing
            ) async throws -> BridgeLibraryRemoval,
        removeUnopenable:
            @escaping @Sendable (String, BridgeLibraryClosing) async throws ->
            BridgeLibraryRemoval,
        finishDeletion:
            @escaping @Sendable (String, BridgeLibraryClosing) async throws ->
            BridgeLibraryRemoval,
        findUnfinished:
            @escaping @Sendable () async throws -> BridgeUnfinishedRemoval?,
        finishUnfinished:
            @escaping @Sendable (BridgeLibrarySetup) async throws ->
            BridgeLibraryRemoval,
        unanswered: UnansweredCount? = nil
    ) {
        self.unanswered = unanswered
        self.makeOpenProgress = makeOpenProgress
        self.makeRemovalSteps = makeRemovalSteps
        self.makeFinishingSteps = makeFinishingSteps
        self.unsentOfClosed = unsentOfClosed
        self.removeClosed = removeClosed
        self.removeUnopenable = removeUnopenable
        self.finishDeletion = finishDeletion
        self.findUnfinished = findUnfinished
        self.finishUnfinished = finishUnfinished
    }

    /// Count what removing `library`, which isn't open, would lose, then run
    /// `question`, which asks the person to confirm it, or runs with nil
    /// after a failure, kept as `failed`. One count runs at a time: another
    /// count, and `dropCount`, end it with its question. Returns the
    /// count's task, which the screen that asked cancels as it goes.
    @discardableResult
    public func count(
        closedLibrary library: BridgeLibrary,
        then question: @escaping @MainActor (RemovalLoss?) async -> Void
    ) -> Task<Void, Never> {
        countAndQuestion.replace(
            "removal count of \(library.id)",
            counting: unanswered
        ) {
            await self.loss(closedLibrary: library)
        } then: { loss in
            await question(loss)
        }
    }

    /// End the count under way with its question, as another action on the
    /// listed libraries starts. Every removal does so as it starts, since a
    /// question answered while it runs would start a second one.
    public func dropCount() {
        countAndQuestion.cancel()
        if counting != nil { counting = nil }
    }

    /// What removing `library` would lose; nil after a failure, kept as
    /// `failed`, and once the caller's task is cancelled. A library that
    /// can't open isn't opened to count. A finishing lets no removal start,
    /// so the count waits for one that runs.
    func loss(closedLibrary library: BridgeLibrary) async -> RemovalLoss? {
        while isRetrying { await task?.value }
        guard !Task.isCancelled else { return nil }
        dismissFailure()
        guard library.isOpenable else {
            logger.info(
                "\(library.id) can't open; removing it loses what it hasn't sent, uncounted"
            )
            return .uncounted
        }
        let progress = makeOpenProgress()
        counting = (library.id, progress)
        // A read that a newer one replaced can end after the newer one
        // started, whose progress it leaves.
        defer { if counting?.progress === progress { counting = nil } }
        do {
            return .counted(
                holdsUnsent: try await unsentOfClosed(
                    library.id,
                    progress.opening
                )
            )
        }
        catch is CancellationError {
            logger.debug("Stopped counting what removing \(library.id) loses")
            return nil
        }
        catch {
            logger.error(
                "Couldn't read what removing \(library.id) loses: \(String(reflecting: error))"
            )
            // A count that was ended asks the person nothing.
            guard !Task.isCancelled else { return nil }
            failed = DisplayError(error)
                .map {
                    FailedRemoval(library: library, error: $0, retry: .ask)
                }
            return nil
        }
    }

    /// Run one removal of `library`, its steps on the library's row, and
    /// note how it ended; a failure is kept as `failed` with `retry`.
    /// Returns the removal's task, which runs to the end.
    private func run(
        _ library: BridgeLibrary,
        retry: FailedRemoval.Retry,
        opening: LibraryOpenProgress? = nil,
        removal:
            @escaping (LibraryClosingSteps) async throws ->
            BridgeLibraryRemoval
    ) -> Task<Void, Never> {
        precondition(task == nil, "one library removal at a time")
        let steps = makeRemovalSteps()
        dropCount()
        removing = RunningRemoval(
            libraryId: library.id,
            sources: LibraryRemovalSources(
                closing: steps.steps,
                opening: opening?.steps
            )
        )
        dismissFailure()
        let task = UnansweredCommand.task(counting: unanswered) { [self] in
            defer {
                removing = nil
                self.task = nil
            }
            do {
                record(try await removal(steps))
            }
            catch {
                logger.error(
                    "Could not remove \(library.id): \(String(reflecting: error))"
                )
                failed = DisplayError(error)
                    .map {
                        FailedRemoval(library: library, error: $0, retry: retry)
                    }
            }
        }
        self.task = task
        return task
    }

    /// Note how a removal ended: this device's files for it may remain to be
    /// deleted.
    public func record(_ removal: BridgeLibraryRemoval) {
        switch removal {
        case .removed:
            unfinished = nil
            unfinishedError = nil
        case .unfinished(let leftover):
            show(leftover)
        }
    }

    private func show(_ removal: BridgeUnfinishedRemoval) {
        logger.error("A library removal didn't finish: \(removal.error)")
        unfinished = removal.filesRemain ? removal : nil
        say(DisplayError(removal.error))
    }

    private func say(_ reason: DisplayError?) {
        unfinishedError = reason
        unfinishedDismissed = false
    }

    /// The person closed the dialog that says why a removal left files. They
    /// are still to delete.
    public func dismissUnfinished() {
        unfinishedDismissed = true
    }

    /// Drop the failure the person has seen.
    public func dismissFailure() {
        if failed != nil { failed = nil }
    }

    /// Delete the files unfinished removals left. Why they remain shows until
    /// this ends: success drops it, and a failure replaces it. Returns the
    /// finishing's task, which runs to the end.
    @discardableResult
    public func retryUnfinished() -> Task<Void, Never> {
        precondition(
            unfinished != nil,
            "Retry shows only for an unfinished removal"
        )
        precondition(task == nil, "one library removal at a time")
        dropCount()
        let steps = makeFinishingSteps()
        finishing = steps
        let task = UnansweredCommand.task(counting: unanswered) { [self] in
            defer {
                finishing = nil
                self.task = nil
            }
            do {
                record(try await finishUnfinished(steps.setup))
            }
            catch {
                // Only the wait for core's answer throws.
                logger.error(
                    "Couldn't finish removing a library: \(String(reflecting: error))"
                )
                // A cancelled wait is no failure, so the reason stays.
                if let failure = DisplayError(error) {
                    say(failure)
                }
            }
        }
        self.task = task
        return task
    }
}

// The removals that a person starts where libraries are listed.
extension LibraryRemovals {
    /// Start removing a library that isn't open, once the person confirmed
    /// `loss`, and return the removal's task, which a caller awaits to know
    /// when it ended. A library that opens is opened to leave its store; one
    /// that can't is removed without opening. The removal runs to its end
    /// even when no caller waits.
    @discardableResult
    public func remove(
        closedLibrary library: BridgeLibrary,
        losing loss: RemovalLoss
    ) -> Task<Void, Never> {
        let libraryId = library.id
        switch loss {
        case .counted:
            let progress = makeOpenProgress()
            return run(library, retry: .remove(loss), opening: progress) {
                steps in
                try await self.removeClosed(
                    libraryId,
                    progress.opening,
                    steps.closing
                )
            }
        case .uncounted:
            return run(library, retry: .remove(loss)) { steps in
                try await self.removeUnopenable(libraryId, steps.closing)
            }
        }
    }

    /// Start finishing the removal of a library whose removal stopped
    /// partway, which never opens again, and return its task.
    @discardableResult
    public func finishRemoving(library: BridgeLibrary) -> Task<Void, Never> {
        run(library, retry: .finish) { steps in
            try await self.finishDeletion(library.id, steps.closing)
        }
    }
}

extension LibraryRemovals {
    /// The production wiring over the process's host.
    public static func live(
        host: BridgeHost,
        bugReporter: BugReports
    ) -> LibraryRemovals {
        live(host: host, wiring: .live(host: host, bugReporter: bugReporter))
    }

    /// The wiring over `host`, which makes its steps and opens its libraries
    /// through `wiring`.
    public static func live(
        host: BridgeHost,
        wiring: HostWiring
    ) -> LibraryRemovals {
        LibraryRemovals(
            makeOpenProgress: wiring.openProgress,
            makeRemovalSteps: wiring.closingSteps,
            makeFinishingSteps: wiring.setupSteps,
            unsentOfClosed: { libraryId, opening in
                try await host.unsentBeforeRemoval(
                    libraryId: libraryId,
                    opening: opening
                )
            },
            removeClosed: { libraryId, opening, closing in
                try await removeClosedLibrary(
                    libraryId,
                    opening: opening,
                    closing: closing,
                    wiring: wiring
                )
            },
            removeUnopenable: { libraryId, closing in
                try await host.removeUnopenableLibrary(
                    libraryId: libraryId,
                    closing: closing
                )
            },
            finishDeletion: { libraryId, closing in
                try await host.finishDeletion(
                    libraryId: libraryId,
                    closing: closing
                )
            },
            findUnfinished: { try await host.unfinishedRemoval() },
            finishUnfinished: { setup in
                try await host.finishRemovals(setup: setup)
            },
            unanswered: wiring.unanswered
        )
    }

    /// Show a removal an earlier run of the app left unfinished, if any.
    public func loadUnfinished() async {
        do {
            if let removal = try await findUnfinished() {
                show(removal)
            }
        }
        catch {
            logger.error(
                "Couldn't read unfinished library removals: \(String(reflecting: error))"
            )
            say(DisplayError(error))
        }
    }

    /// Leaving the store runs on an open handle, so the library opens first,
    /// writing its steps to `opening`, then the removal writes its own to
    /// `closing`. A removal that failed closes the handle it opened.
    nonisolated private static func removeClosedLibrary(
        _ libraryId: String,
        opening: BridgeLibraryOpening,
        closing: BridgeLibraryClosing,
        wiring: HostWiring
    ) async throws -> BridgeLibraryRemoval {
        let app = try await DetachedWork.run {
            try wiring.openHandle(libraryId, false, opening)
        }
        do {
            return try await app.removeLibrary(closing: closing)
        }
        catch {
            await close(app, libraryId: libraryId)
            throw error
        }
    }

    nonisolated private static func close(
        _ app: AppHandle,
        libraryId: String
    ) async {
        do {
            try await DetachedWork.run { try app.closeLibrary(closing: nil) }
        }
        catch {
            logger.error(
                "Couldn't close \(libraryId) after its removal stopped: \(String(reflecting: error))"
            )
        }
    }
}

/// The steps a library row can show during a count or removal.
public enum LibraryRemovalProgress: Sendable {
    case counting(LatestSource<BridgeOpenProgress>)
    case removing(LibraryRemovalSources)

    public var opening: LatestSource<BridgeOpenProgress>? {
        switch self {
        case .counting(let steps): steps
        case .removing(let sources): sources.opening
        }
    }

    public var closing: LatestSource<BridgeClosingProgress>? {
        if case .removing(let sources) = self { return sources.closing }
        return nil
    }
}

/// The steps of a removal: its own, and the open's when it opens the library
/// first.
public struct LibraryRemovalSources: Sendable {
    public let closing: LatestSource<BridgeClosingProgress>
    public let opening: LatestSource<BridgeOpenProgress>?

    public init(
        closing: LatestSource<BridgeClosingProgress>,
        opening: LatestSource<BridgeOpenProgress>?
    ) {
        self.closing = closing
        self.opening = opening
    }
}

/// A removal of a library that isn't open, with the steps it runs once the
/// library is open, or at once for one that can't open.
public struct RunningRemoval: Sendable {
    public let libraryId: String
    public let sources: LibraryRemovalSources
}
