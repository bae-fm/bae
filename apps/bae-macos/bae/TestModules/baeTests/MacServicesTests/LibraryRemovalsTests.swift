import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import BaeKitServices
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

/// What a closed library's removal asks the bridge for, in order.
private actor ClosedLibraryBridge {
    private(set) var calls: [String] = []

    func unsent(_ libraryId: String) -> Bool {
        calls.append("unsent \(libraryId)")
        return true
    }

    func remove(_ libraryId: String) -> BridgeLibraryRemoval {
        calls.append("remove \(libraryId)")
        return .removed
    }

    func removeUnopenable(_ libraryId: String) -> BridgeLibraryRemoval {
        calls.append("remove unopenable \(libraryId)")
        return .removed
    }

    func finishDeletion(_ libraryId: String) -> BridgeLibraryRemoval {
        calls.append("finish removing \(libraryId)")
        return .removed
    }
}

/// The removals a bridge call reads while it runs, set once they exist.
/// Held weakly: the removals hold that call, so a strong hold would keep
/// both, and the test's host with them, past the test.
@MainActor
private final class WatchedRemovals {
    weak var removals: LibraryRemovals?
}

private func library(
    _ state: BridgeLibraryState,
    offersOpen: Bool = true
) -> BridgeLibrary {
    BridgeLibrary(
        id: "library-1",
        name: "Library",
        path: "/libraries/library-1",
        state: state,
        isActive: false,
        offersOpen: offersOpen
    )
}

private let deletionStopped = BridgeLibraryState.deletionUnfinished(
    lineKey: "core.error.deletion_unfinished"
)
private let openable = library(.openable(storage: nil))
private let unopenable: [BridgeLibrary] = [
    library(
        .unreadable(
            error: .Diagnostic(category: .config, detail: "settings")
        ),
        offersOpen: false
    ),
    library(
        .replacementUnfinished(
            by: .restore,
            lineKey: "core.error.replacement_unfinished.restore"
        )
    ),
    library(deletionStopped),
]

@MainActor
@Suite("LibraryRemovals closed libraries")
struct LibraryRemovalsClosedLibraryTests {
    private let host = FakeBridgeHost()

    private let bridge = ClosedLibraryBridge()

    private var removals: LibraryRemovals {
        let bridge = bridge
        let host = host
        return LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { libraryId, _ in
                BridgeBeforeRemoval(
                    holdsUnsent: await bridge.unsent(libraryId),
                    computerAway: nil
                )
            },
            removeClosed: { libraryId, _, _ in await bridge.remove(libraryId) },
            removeUnopenable: { libraryId, _ in
                await bridge.removeUnopenable(libraryId)
            },
            finishDeletion: { libraryId, _ in
                await bridge.finishDeletion(libraryId)
            },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed }
        )
    }

    private func remove(
        with removals: LibraryRemovals,
        losing loss: RemovalLoss
    ) async {
        await removals.remove(closedLibrary: openable, losing: loss).value
    }

    @Test("what removal loses is read without removing anything")
    func readingLosesNothing() async {
        let removals = removals
        let loss = await removals.loss(closedLibrary: openable)

        guard case .counted(let holdsUnsent, _) = loss else {
            Issue.record("a library that opens has its changes counted")
            return
        }
        #expect(holdsUnsent)
        #expect(await bridge.calls == ["unsent library-1"])
        #expect(removals.failed == nil)
    }

    @Test(
        "a library that can't open isn't opened to count",
        arguments: unopenable
    )
    func unopenableIsUncounted(library: BridgeLibrary) async {
        let removals = removals
        let loss = await removals.loss(closedLibrary: library)

        guard case .uncounted = loss else {
            Issue.record("a library that can't open has nothing counted")
            return
        }
        #expect(await bridge.calls.isEmpty)
        #expect(removals.failed == nil)
    }

    @Test("a confirmed count removes by opening the library, once")
    func confirmedRemovalRemoves() async {
        let removals = removals
        await remove(
            with: removals,
            losing: .counted(holdsUnsent: true)
        )

        #expect(await bridge.calls == ["remove library-1"])
        #expect(removals.failed == nil)
        #expect(removals.unfinishedError == nil)
        #expect(removals.removing == nil)
    }

    @Test("finishing a stopped removal finishes it without opening, once")
    func finishingRemovesWithoutOpening() async {
        let removals = removals
        await removals.finishRemoving(library: library(deletionStopped)).value

        #expect(await bridge.calls == ["finish removing library-1"])
        #expect(removals.failed == nil)
        #expect(removals.unfinishedError == nil)
        #expect(removals.removing == nil)
    }

    @Test("a confirmed uncounted loss removes without opening, once")
    func confirmedUncountedRemovesWithoutOpening() async {
        let removals = removals
        await remove(with: removals, losing: .uncounted)

        #expect(await bridge.calls == ["remove unopenable library-1"])
        #expect(removals.failed == nil)
        #expect(removals.unfinishedError == nil)
        #expect(removals.removing == nil)
    }

    @Test("a removal that fails keeps what was confirmed, for Retry")
    func failedRemovalKeepsWhatWasConfirmed() async {
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                Issue.record("nothing is counted")
                return .nothingLost
            },
            removeClosed: { _, _, _ in
                Issue.record("the library isn't opened")
                return .removed
            },
            removeUnopenable: { _, _ in
                throw BridgeError.Diagnostic(category: .config, detail: "x")
            },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed }
        )

        await removals.remove(
            closedLibrary: library(deletionStopped),
            losing: .uncounted
        )
        .value

        #expect(removals.failed?.library.id == "library-1")
        guard case .remove(.uncounted) = removals.failed?.retry else {
            Issue.record("Retry runs the confirmed removal again")
            return
        }
        #expect(removals.unfinishedError == nil)
        #expect(removals.unfinished == nil)
        #expect(removals.removing == nil)

        removals.dismissFailure()
        #expect(removals.failed == nil)
    }

    @Test("a removal that leaves files behind is not a failed removal")
    func leftoverFilesAreNotAFailure() async {
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                Issue.record("nothing is counted")
                return .nothingLost
            },
            removeClosed: { _, _, _ in
                .unfinished(
                    removal: BridgeUnfinishedRemoval(
                        error: .Diagnostic(category: .config, detail: "x"),
                        filesRemain: true,
                        canRetry: false
                    )
                )
            },
            removeUnopenable: { _, _ in
                Issue.record("the library opens")
                return .removed
            },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed }
        )

        await remove(
            with: removals,
            losing: .counted(holdsUnsent: false)
        )

        #expect(removals.failed == nil)
        #expect(removals.unfinished != nil)
        #expect(removals.unfinishedError != nil)
    }

    /// A library that can't open is removed with steps all the same, which
    /// its row draws in place of its detail line.
    @Test("a removal without opening writes its steps where the row reads them")
    func uncountedRemovalWritesItsSteps() async {
        let watched = WatchedRemovals()
        let steps = host.closingSteps()
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { steps },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                Issue.record("nothing is counted")
                return .nothingLost
            },
            removeClosed: { _, _, _ in
                Issue.record("the library isn't opened")
                return .removed
            },
            removeUnopenable: { libraryId, closing in
                #expect(closing === steps.closing)
                let shown = await MainActor.run {
                    watched.removals?.progress(for: libraryId)
                }
                #expect(shown?.closing == steps.steps)
                #expect(shown?.opening == nil)
                return .removed
            },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed }
        )
        watched.removals = removals

        await remove(with: removals, losing: .uncounted)

        #expect(removals.failed == nil)
        #expect(removals.unfinishedError == nil)
        #expect(removals.removing == nil)
    }

    @Test("a count that fails asks again on Retry")
    func failedCountAsksAgain() async {
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                throw BridgeError.Diagnostic(category: .database, detail: "x")
            },
            removeClosed: { _, _, _ in
                Issue.record("nothing is removed")
                return .removed
            },
            removeUnopenable: { _, _ in
                Issue.record("nothing is removed")
                return .removed
            },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed }
        )

        #expect(await removals.loss(closedLibrary: openable) == nil)
        guard case .ask = removals.failed?.retry else {
            Issue.record("Retry counts and asks again")
            return
        }
        #expect(removals.failed?.library.id == "library-1")
        #expect(removals.unfinishedError == nil)
    }
}

@Suite("LibraryRemovalConfirmation")
struct LibraryRemovalConfirmationTests {
    @Test("a library that syncs is removed, one that doesn't is deleted")
    func ending() {
        let synced = library(
            .openable(
                storage: .s3(
                    bucket: "music-library",
                    region: "us-east-1",
                    endpoint: nil,
                    profile: nil
                )
            )
        )
        #expect(LibraryRemovalConfirmation.Ending(of: synced) == .remove)
        #expect(LibraryRemovalConfirmation.Ending(of: openable) == .delete)
    }

    @Test(
        "a library that can't open is removed, never deleted",
        arguments: unopenable
    )
    func unopenableEnding(library: BridgeLibrary) {
        #expect(LibraryRemovalConfirmation.Ending(of: library) == .remove)
    }

    @Test("only unsent work the bridge counts warns")
    func warnsOfUnsent() {
        #expect(
            LibraryRemovalConfirmation.warnsOfUnsent(
                .counted(holdsUnsent: true),
                removing: openable
            )
        )
        #expect(
            !LibraryRemovalConfirmation.warnsOfUnsent(
                .counted(holdsUnsent: false),
                removing: openable
            )
        )
        #expect(
            !LibraryRemovalConfirmation.warnsOfUnsent(
                .uncounted,
                removing: openable
            )
        )
    }

    @Test("a counted loss is followed by the message for the ending")
    func countedLoss() {
        let text = LibraryRemovalConfirmation.message(
            for: openable,
            losing: .counted(holdsUnsent: true)
        )
        #expect(text == LibraryRemovalConfirmation.message(syncs: false))
    }

    @Test(
        "the library that this Mac keeps is deleted, and its message says what ends",
        arguments: [openable] + unopenable,
        [RemovalLoss.counted(holdsUnsent: true), .uncounted]
    )
    func deletingALibraryKeptHere(library: BridgeLibrary, loss: RemovalLoss) {
        var library = library
        library.keptHere = true
        #expect(LibraryRemovalConfirmation.Ending(of: library) == .delete)
        #expect(
            LibraryRemovalConfirmation.message(for: library, losing: loss)
                == "Sync will end for your other devices, which keep what they have. Your audio files stay in their folders. bae will delete the files other computers sent to this Mac, and this library’s restore code from iCloud Keychain."
        )
        #expect(
            !LibraryRemovalConfirmation.warnsOfUnsent(loss, removing: library)
        )
    }

    @Test(
        "a library that another computer keeps says where it remains, or that the computer does not answer",
        arguments: [false, true]
    )
    func aLibraryOnAnotherComputerStaysThere(holdsUnsent: Bool) {
        let library = library(
            .openable(storage: .ownComputer(computer: "Ana’s Mac"))
        )
        #expect(LibraryRemovalConfirmation.Ending(of: library) == .remove)
        #expect(
            LibraryRemovalConfirmation.message(
                for: library,
                losing: .counted(holdsUnsent: holdsUnsent)
            )
                == "The library will remain on Ana’s Mac and on your other devices."
        )
        let away = RemovalLoss.counted(
            holdsUnsent: holdsUnsent,
            computerAway: "Ana’s Mac"
        )
        #expect(
            LibraryRemovalConfirmation.message(for: library, losing: away)
                == "Ana’s Mac does not answer. bae will remove the library from this Mac, which stays in the library’s list of devices."
        )
        #expect(
            LibraryRemovalConfirmation.warnsOfUnsent(away, removing: library)
                == holdsUnsent
        )
    }

    @Test(
        "a library that can't open says so, with no counts",
        arguments: unopenable
    )
    func uncountedLoss(library: BridgeLibrary) {
        let text = LibraryRemovalConfirmation.message(
            for: library,
            losing: .uncounted
        )
        #expect(
            text
                == String(
                    localized:
                        "This library cannot be opened, so any changes on this Mac that were not sent are lost. Its copy on this Mac is deleted; if the library is kept in the cloud, it stays there."
                )
        )
    }
}

/// A removal an earlier run left unfinished, as the host reports it until
/// finishing it succeeds.
private actor UnfinishedRemovalBridge {
    private var remaining = true
    private var failures: Int
    private(set) var finishes = 0
    /// The setup each finish was handed, to write its steps into.
    private(set) var setups: [BridgeLibrarySetup] = []

    init(failures: Int) {
        self.failures = failures
    }

    func find() -> BridgeUnfinishedRemoval? {
        remaining
            ? BridgeUnfinishedRemoval(
                error: .Diagnostic(category: .network, detail: "files remain"),
                filesRemain: true,
                canRetry: true
            )
            : nil
    }

    func finish(_ setup: BridgeLibrarySetup) -> BridgeLibraryRemoval {
        finishes += 1
        setups.append(setup)
        if failures > 0 {
            failures -= 1
            return .unfinished(
                removal: BridgeUnfinishedRemoval(
                    error: .Diagnostic(category: .network, detail: "denied"),
                    filesRemain: true,
                    canRetry: true
                )
            )
        }
        remaining = false
        return .removed
    }
}

extension LibraryRemovalsClosedLibraryTests {
    @Test("a read that ends late leaves a newer read's progress")
    func anEarlierReadKeepsTheNewerProgress() async throws {
        let host = host
        let (starts, start) = AsyncStream.makeStream(
            of: CheckedContinuation<Void, Never>.self
        )
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                await withCheckedContinuation { start.yield($0) }
                return .nothingLost
            },
            removeClosed: { libraryId, _, _ in await bridge.remove(libraryId) },
            removeUnopenable: { libraryId, _ in
                await bridge.removeUnopenable(libraryId)
            },
            finishDeletion: { libraryId, _ in
                await bridge.finishDeletion(libraryId)
            },
            findUnfinished: { nil },
            finishUnfinished: { _ in .removed }
        )
        var reads = starts.makeAsyncIterator()
        let first = Task { await removals.loss(closedLibrary: openable) }
        let endFirst = try #require(await reads.next())
        let second = Task { await removals.loss(closedLibrary: openable) }
        let endSecond = try #require(await reads.next())

        endFirst.resume()
        _ = await first.value

        #expect(removals.progress(for: openable.id) != nil)
        #expect(removals.isBusy)

        endSecond.resume()
        _ = await second.value
        #expect(!removals.isBusy)
    }
}

@MainActor
@Suite("LibraryRemovals unfinished removals")
struct LibraryRemovalsUnfinishedTests {
    private let host = FakeBridgeHost()

    @Test("a removal left unfinished shows at launch until a retry finishes it")
    func retryFinishesAnEarlierRemoval() async throws {
        let bridge = UnfinishedRemovalBridge(failures: 1)
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                .nothingLost
            },
            removeClosed: { _, _, _ in .removed },
            removeUnopenable: { _, _ in .removed },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: { await bridge.find() },
            finishUnfinished: { await bridge.finish($0) }
        )

        await removals.loadUnfinished()
        #expect(removals.unfinished != nil)
        #expect(removals.unfinishedError != nil)

        removals.retryUnfinished()
        try await Wait.until { !removals.isRetrying }
        #expect(removals.unfinished != nil)
        #expect(removals.unfinishedError != nil)

        removals.retryUnfinished()
        let shown = removals.finishing
        #expect(shown != nil, "a retry shows its steps while it runs")
        #expect(removals.isBusy, "no other removal starts while it runs")
        #expect(
            removals.unfinishedError != nil,
            "why the files remain shows while the retry runs"
        )
        try await Wait.until { !removals.isRetrying }
        #expect(removals.unfinished == nil)
        #expect(removals.unfinishedError == nil)
        #expect(removals.finishing == nil)
        #expect(await bridge.finishes == 2)
        #expect(
            await bridge.setups.last === shown?.setup,
            "the retry writes its steps where they show"
        )
    }

    @Test("a count asked for while removals finish waits for them")
    func aCountWaitsForTheFinishing() async throws {
        let (finishes, finish) = AsyncStream.makeStream(
            of: CheckedContinuation<Void, Never>.self
        )
        let counts = Recorded(0)
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                counts.change { $0 += 1 }
                return .nothingLost
            },
            removeClosed: { _, _, _ in .removed },
            removeUnopenable: { _, _ in .removed },
            finishDeletion: { _, _ in .removed },
            findUnfinished: {
                BridgeUnfinishedRemoval(
                    error: .Diagnostic(category: .network, detail: "offline"),
                    filesRemain: true,
                    canRetry: true
                )
            },
            finishUnfinished: { _ in
                await withCheckedContinuation { finish.yield($0) }
                return .removed
            }
        )
        await removals.loadUnfinished()
        var held = finishes.makeAsyncIterator()
        removals.retryUnfinished()
        let end = try #require(await held.next())
        let (asked, ask) = AsyncStream.makeStream(of: Void.self)
        let loss = Task {
            ask.yield()
            return await removals.loss(closedLibrary: openable)
        }
        for await _ in asked { break }

        #expect(counts.value == 0, "the count waits for the finishing")

        end.resume()
        #expect(await loss.value != nil)
        #expect(counts.value == 1)
    }

    @Test("a removal that stopped before the delete shows without Retry")
    func stoppedBeforeTheDelete() async {
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                .nothingLost
            },
            removeClosed: { _, _, _ in .removed },
            removeUnopenable: { _, _ in .removed },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: {
                BridgeUnfinishedRemoval(
                    error: .Diagnostic(category: .config, detail: "still here"),
                    filesRemain: false,
                    canRetry: false
                )
            },
            finishUnfinished: { _ in
                Issue.record("nothing to finish")
                return .removed
            }
        )

        await removals.loadUnfinished()
        #expect(removals.unfinished == nil)
        #expect(removals.unfinishedError != nil)
    }

    @Test("files no retry can delete show without Retry")
    func filesNoRetryCanDelete() async {
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                .nothingLost
            },
            removeClosed: { _, _, _ in .removed },
            removeUnopenable: { _, _ in .removed },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: {
                BridgeUnfinishedRemoval(
                    error: .Diagnostic(
                        category: .databaseDamaged,
                        detail: "still here"
                    ),
                    filesRemain: true,
                    canRetry: false
                )
            },
            finishUnfinished: { _ in
                Issue.record("nothing to finish")
                return .removed
            }
        )

        await removals.loadUnfinished()
        #expect(removals.unfinished?.canRetry == false)
        #expect(removals.unfinishedError != nil)
    }

    @Test("nothing shows when no removal was left unfinished")
    func nothingLeft() async {
        let removals = LibraryRemovals(
            makeOpenProgress: { host.openProgress() },
            makeRemovalSteps: { host.closingSteps() },
            makeFinishingSteps: { host.setupSteps() },
            beforeRemoval: { _, _ in
                .nothingLost
            },
            removeClosed: { _, _, _ in .removed },
            removeUnopenable: { _, _ in .removed },
            finishDeletion: { _, _ in
                Issue.record("no removal is finished")
                return .removed
            },
            findUnfinished: { nil },
            finishUnfinished: { _ in
                Issue.record("nothing to finish")
                return .removed
            }
        )

        await removals.loadUnfinished()
        #expect(removals.unfinished == nil)
        #expect(removals.unfinishedError == nil)
    }
}

extension BridgeBeforeRemoval {
    /// The library has sent each change, and its computer, if it has one,
    /// answered.
    fileprivate static let nothingLost = BridgeBeforeRemoval(
        holdsUnsent: false,
        computerAway: nil
    )
}
