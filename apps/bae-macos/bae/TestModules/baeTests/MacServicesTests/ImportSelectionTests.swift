import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
@Suite(.timeLimit(.minutes(1)))
struct ImportSelectionTests {
    @Test("Acting on the selection before the sidebar shows a list fails")
    func actingBeforeAListFails() async {
        var errors: [any Error] = []
        let selection = ImportSelection(
            operations: .stub(run: { _, _, _, _ in
                Issue.record("no list to act on")
                return []
            }),
            onError: { errors.append($0) }
        )
        selection.selectAll()
        #expect(errors.count == 1)
        await #expect(throws: ImportSelectionError.self) {
            try await selection.sourceFolders()
        }
        let uiStore = UiStore()
        await selection.start(.skip, uiStore: uiStore) { _, run in
            _ = await run()
        }?
        .value
        #expect(uiStore.lastError != nil)
    }

    /// A change to the rows the list shows adds to the kept keys or takes
    /// out of them, so a key whose row the list hides stays. Selecting
    /// exactly some rows, as a plain click and Select All do, lets it go.
    @Test("Only a replacing gesture lets go of a key the list hides")
    func replacingGesturesLetGoOfHiddenKeys() async throws {
        let hidden = Data("/music/Hidden".utf8)
        let shown = Data("/music/Shown".utf8)
        let other = Data("/music/Other".utf8)
        let selection = ImportSelection.onList(
            operations: .stub(
                keysBetween: { _, _, _ in [shown, other] },
                allKeys: { _ in [shown, other] }
            )
        )

        selection.select([hidden])
        selection.edit(
            .adjust(add: [shown], remove: [], range: nil),
            pick: .commandClick(pressed: shown)
        )
        #expect(selection.keys == [hidden, shown])
        selection.edit(
            .adjust(add: [], remove: [shown], range: nil),
            pick: .commandClick(pressed: shown)
        )
        #expect(selection.keys == [hidden])
        selection.edit(
            .adjust(
                add: [],
                remove: [],
                range: ImportListSelectionRequest.Run(from: shown, to: other)
            ),
            pick: .shift(reached: other)
        )
        try await Wait.until { selection.keys == [hidden, shown, other] }

        selection.edit(
            .only([shown]),
            pick: .click(pressed: shown, selected: [shown])
        )
        #expect(selection.keys == [shown])

        selection.select([hidden])
        selection.selectAll()
        try await Wait.until { selection.keys == [shown, other] }
    }

    /// How the pane draws them is the `import-bulk-selection` shot's.
    @Test("The pane draws the selection's offers with their counts")
    func selectionPaneRenders() {
        let selection = PreviewData.selectedImportTabPair()
        let counts = Dictionary(
            uniqueKeysWithValues:
                ImportCandidateActionOffer.selection(
                    selection.summary
                )
                .map { ($0.action, $0.applicable) }
        )
        #expect(counts[.import] == 1)
        #expect(counts[.skip] == 2)
        #expect(counts[.restore] == nil)
        #expect(counts[.combine] == 0)
        #expect(counts[.revealFolder] == 2)
    }
}

/// The bulk actions that run over the selection.
@MainActor
@Suite("Actions over the selection", .timeLimit(.minutes(1)))
struct ImportSelectionActionTests {
    @Test("An action before a list fails for each selected release")
    func anActionBeforeAListAnswersEachSelectedRow() async throws {
        let first = Data("/music/First".utf8)
        let second = Data("/music/Second".utf8)
        let selection = ImportSelection(
            operations: .stub(run: { _, _, _, _ in
                Issue.record("no list to act on")
                return []
            }),
            onError: { Issue.record($0) }
        )
        selection.select([first, second])
        let uiStore = UiStore()
        var failed: Set<Data> = []
        let started = selection.start(.skip, uiStore: uiStore) { _, run in
            failed = await run()
        }
        try await #require(started).value
        #expect(failed == [first, second])
        #expect(uiStore.lastError != nil)
    }

    @Test("A second action asked for while one runs never reaches core")
    func anActionAskedForWhileOneRunsAnswersEachSelectedRow() async throws {
        let entered = AsyncStream<Void>.makeStream()
        let release = AsyncStream<Void>.makeStream()
        let sent = CallLog<[Data]>()
        let album = Data("/music/Album".utf8)
        let selection = ImportSelection.onList(
            operations: .stub(run: { _, _, keys, _ in
                sent.record(keys)
                entered.continuation.yield(())
                for await _ in release.stream { break }
                return []
            })
        )
        selection.select([album])
        let started = selection.start(
            .skip,
            uiStore: UiStore(),
            around: { _, run in _ = await run() }
        )
        let task = try #require(started)
        var iterator = entered.stream.makeAsyncIterator()
        await iterator.next()
        let second = selection.start(
            .skip,
            uiStore: UiStore(),
            around: { _, run in _ = await run() }
        )
        #expect(second == nil)
        release.continuation.yield(())
        await task.value
        #expect(sent.all == [[album]])
    }

    @Test("An action that fails on no release shows no error")
    func anActionWithNoFailedRowShowsNoError() async throws {
        let selection = ImportSelection.onList(
            operations: .stub(run: { _, _, _, _ in [] })
        )
        selection.select([Data("/music/Album".utf8)])
        let uiStore = UiStore()
        let started = selection.start(
            .import,
            uiStore: uiStore,
            around: { _, run in _ = await run() }
        )
        try await #require(started).value
        #expect(uiStore.lastError == nil)
    }

    @Test("A running action can be cancelled and rejects a second one")
    func cancelRunningAction() async throws {
        let entered = AsyncStream<Void>.makeStream()
        let selection = ImportSelection.onList(
            operations: .stub(run: { _, _, _, _ in
                entered.continuation.yield(())
                try await Task.neverAnswers()
            })
        )
        let uiStore = UiStore()
        let started = selection.start(
            .skip,
            uiStore: uiStore,
            around: { _, run in _ = await run() }
        )
        let task = try #require(started)
        var iterator = entered.stream.makeAsyncIterator()
        await iterator.next()
        let second = selection.start(
            .skip,
            uiStore: uiStore,
            around: { _, run in _ = await run() }
        )
        #expect(second == nil)
        selection.cancel()
        await task.value
        entered.continuation.finish()
        #expect(!selection.isRunning)
        #expect(uiStore.lastError == nil)
    }

    @Test("A selection action that may not start asks core for nothing")
    func aSelectionActionThatMayNotStartSendsNothing() async throws {
        let selection = ImportSelection.onList(
            operations: .stub(run: { _, _, _, _ in
                Issue.record("The action ran though it may not start")
                return []
            })
        )
        let started = selection.start(
            .skip,
            uiStore: UiStore(),
            around: { _, _ in }
        )
        try await #require(started).value
        #expect(!selection.isRunning)
    }

    @Test(
        "The action runs in core over the kept keys, and the error line names each row it failed on"
    )
    func failuresNameEachRow() async {
        let requested = CallLog<BridgeCandidateAction>()
        let sent = CallLog<[Data]>()
        let album = Data("/music/Album".utf8)
        let other = Data("/music/Other Album".utf8)
        let selection = ImportSelection.onList(
            operations: .stub(run: { _, action, keys, _ in
                requested.record(action)
                sent.record(keys)
                return [
                    BridgeSelectionActionFailure(
                        candidateKey: Data("/music/Album".utf8),
                        name: "Album",
                        error: .Diagnostic(
                            category: .candidateBeingIdentified,
                            detail: "still being identified"
                        )
                    ),
                    BridgeSelectionActionFailure(
                        candidateKey: Data("/music/Other Album".utf8),
                        name: "Other Album",
                        error: .Diagnostic(
                            category: .candidateBeingIdentified,
                            detail: "still being identified"
                        )
                    ),
                ]
            })
        )
        selection.select([album, other])
        let uiStore = UiStore()
        await selection.start(.import, uiStore: uiStore) { _, run in
            _ = await run()
        }?
        .value

        #expect(requested.all == [.import])
        #expect(sent.all.map(Set.init) == [[album, other]])
        let line = uiStore.lastError?.line ?? ""
        #expect(line.contains("Album"))
        #expect(line.contains("Other Album"))
        #expect(
            line.contains(
                localizedCoreString(
                    "core.import.error.candidate_being_identified"
                )
            )
        )
        #expect(!selection.isRunning)
    }

    /// The pane's native line follows the stream the action's run feeds,
    /// and the action stops running once the run ends.
    @Test("Core's progress reaches the pane's line while the action runs")
    func progressFollowsCore() async throws {
        let release = AsyncStream<Void>.makeStream()
        let progress = LatestStream<BridgeSelectionActionProgress>.written()
        let selection = ImportSelection.onList(
            operations: .stub(
                progressStream: { progress.stream },
                run: { _, _, _, _ in
                    await progress.set(
                        BridgeSelectionActionProgress(
                            completed: 1,
                            total: 3,
                            fraction: 1.0 / 3
                        )
                    )
                    for await _ in release.stream { break }
                    return []
                }
            )
        )
        let started = selection.start(
            .skip,
            uiStore: UiStore(),
            around: { _, run in _ = await run() }
        )
        let task = try #require(started)
        try await Wait.until { selection.running != nil }
        guard
            case .overRows(let action, let source) = try #require(
                selection.running
            )
        else {
            Issue.record("the run is no action over rows")
            return
        }
        #expect(action == .skip)
        let shown = CallLog<BridgeSelectionActionProgress?>()
        let following = ValueFollowing<BridgeSelectionActionProgress> {
            value,
            _ in shown.record(value)
        }
        following.follow(source)
        try await Wait.until {
            shown.all.last
                == BridgeSelectionActionProgress(
                    completed: 1,
                    total: 3,
                    fraction: 1.0 / 3
                )
        }
        following.stop()
        release.continuation.yield(())
        await task.value
        #expect(selection.running == nil)
        #expect(!selection.isRunning)
    }
}

/// Combining and separating send the kept keys, and the release they make
/// or return becomes the selection.
@MainActor
@Suite("The selection after combining and separating")
struct ImportSelectionReplacementTests {
    nonisolated private static let parts = [
        Data("/music/Box/1".utf8), Data("/music/Box/2".utf8),
    ]
    nonisolated private static let combined = Data("grouping-new".utf8)

    @Test("combining selects the release it makes")
    func combiningSelectsTheRelease() async throws {
        let sent = CallLog<[Data]>()
        let selection = ImportSelection.onList(
            operations: .stub(combine: { _, keys in
                sent.record(keys)
                return Self.combined
            })
        )
        selection.select(Set(Self.parts))
        let key = try await selection.combine(Set(Self.parts))
        #expect(key == Self.combined)
        #expect(sent.all.map(Set.init) == [Set(Self.parts)])
        #expect(selection.keys == [Self.combined])
    }

    @Test("separating selects the releases it returns")
    func separatingSelectsTheReleases() async throws {
        let selection = ImportSelection.onList(
            operations: .stub(separate: { _, _ in Self.parts })
        )
        selection.select([Self.combined])
        try await selection.separate(Self.combined)
        #expect(selection.keys == Set(Self.parts))
    }
}

/// A click while core reads the keys of a Shift-click range or of Select
/// All cancels that read, so its answer never replaces the click.
@MainActor
@Suite("A later click cancels a key read", .timeLimit(.minutes(1)))
struct ImportSelectionKeysReadTests {
    nonisolated private static let clicked = Data("/music/Clicked".utf8)

    /// Operations whose key reads wait until cancelled, recording each read
    /// that starts in `entered` and each one cancelled in `cancelled`.
    private static func waiting(
        entered: AsyncStream<Void>.Continuation,
        cancelled: CallLog<Void>
    ) -> ImportSelectionOperations {
        let read: @Sendable () async throws -> [Data] = {
            entered.yield(())
            do { try await Task.neverAnswers() }
            catch {
                cancelled.record(())
                throw error
            }
        }
        return .stub(
            keysBetween: { _, _, _ in try await read() },
            allKeys: { _ in try await read() }
        )
    }

    @Test("a click while core reads Select All's keys cancels the read")
    func clickCancelsSelectAll() async throws {
        let entered = AsyncStream<Void>.makeStream()
        let cancelled = CallLog<Void>()
        let selection = ImportSelection.onList(
            operations: Self.waiting(
                entered: entered.continuation,
                cancelled: cancelled
            )
        )
        selection.selectAll()
        var iterator = entered.stream.makeAsyncIterator()
        await iterator.next()
        selection.select([Self.clicked])
        try await Wait.until { cancelled.all.count == 1 }
        #expect(selection.keys == [Self.clicked])
    }

    @Test("a click while core reads a Shift-click's range cancels the read")
    func clickCancelsRange() async throws {
        let entered = AsyncStream<Void>.makeStream()
        let cancelled = CallLog<Void>()
        let selection = ImportSelection.onList(
            operations: Self.waiting(
                entered: entered.continuation,
                cancelled: cancelled
            )
        )
        let (from, to) = (Data("/music/A".utf8), Data("/music/C".utf8))
        selection.edit(
            .adjust(
                add: [from, to],
                remove: [],
                range: .init(from: from, to: to)
            ),
            pick: .shift(reached: to)
        )
        #expect(selection.keys == [from, to])
        var iterator = entered.stream.makeAsyncIterator()
        await iterator.next()
        selection.select([Self.clicked])
        try await Wait.until { cancelled.all.count == 1 }
        #expect(selection.keys == [Self.clicked])
    }

    @Test("the range core reads joins the kept keys")
    func rangeJoinsTheKeptKeys() async throws {
        let between = [Data("/music/A".utf8), Data("/music/B".utf8)]
        let selection = ImportSelection.onList(
            operations: .stub(keysBetween: { _, _, _ in between })
        )
        selection.select([Self.clicked])
        selection.edit(
            .adjust(
                add: [between[0]],
                remove: [],
                range: .init(from: between[0], to: between[1])
            ),
            pick: .shift(reached: between[1])
        )
        try await Wait.until { selection.keys.count == 3 }
        #expect(selection.keys == Set(between + [Self.clicked]))
    }
}

/// ImportSelection makes each change a click or key asks for to the keys it
/// holds when the change arrives.
@MainActor
@Suite("Edits to the kept keys")
struct ImportSelectionEditTests {
    @Test("a Command-click changes its own row and keeps a hidden one")
    func adjustKeepsTheOtherKeys() {
        let (hidden, shown, clicked) = (
            Data("/music/Hidden".utf8), Data("/music/Shown".utf8),
            Data("/music/Clicked".utf8)
        )
        let selection = ImportSelection.onList()
        selection.select([hidden, shown])
        selection.edit(
            .adjust(add: [clicked], remove: [shown], range: nil),
            pick: .commandClick(pressed: clicked)
        )
        #expect(selection.keys == [hidden, clicked])
        selection.edit(
            .only([shown]),
            pick: .click(pressed: shown, selected: [shown])
        )
        #expect(selection.keys == [shown])
    }
}

/// What the arrow keys and Shift gestures move from after each change of the
/// selection.
@MainActor
@Suite("The releases the keys and gestures move from", .timeLimit(.minutes(1)))
struct ImportSelectionPickedTests {
    nonisolated private static let first = Data("/music/A".utf8)
    nonisolated private static let second = Data("/music/B".utf8)
    nonisolated private static let third = Data("/music/C".utf8)

    @Test("one release selected alone is picked, several and none are not")
    func oneSelectedAloneIsPicked() {
        let selection = ImportSelection.onList()
        selection.select([Self.first])
        #expect(selection.picked == .alone(Self.first))
        selection.select([Self.first, Self.second])
        #expect(selection.picked == nil)
        selection.select([Self.first])
        selection.select([])
        #expect(selection.picked == nil)
    }

    @Test("Select All picks none once core answers it")
    func selectAllPicksNone() async throws {
        let selection = ImportSelection.onList(
            operations: .stub(allKeys: { _ in [Self.first, Self.second] })
        )
        selection.select([Self.first])
        selection.selectAll()
        try await Wait.until { selection.keys.count == 2 }
        #expect(selection.picked == nil)
    }

    @Test("a click and a Command-click pick the release the keys move from")
    func theArrowsMoveFromTheReleasePickedLast() {
        let selection = ImportSelection.onList()
        selection.edit(
            .only([Self.first]),
            pick: .click(pressed: Self.first, selected: [Self.first])
        )
        #expect(selection.picked?.cursor == Self.first)
        selection.edit(
            .adjust(add: [Self.second], remove: [], range: nil),
            pick: .commandClick(pressed: Self.second)
        )
        #expect(selection.picked?.cursor == Self.second)
        selection.edit(
            .adjust(add: [], remove: [Self.first], range: nil),
            pick: .commandClick(pressed: Self.first)
        )
        #expect(selection.keys == [Self.second])
        #expect(selection.picked?.cursor == Self.first)
        selection.select([Self.third])
        #expect(selection.picked?.cursor == Self.third)
    }

    @Test("hiding the release picked last leaves the arrow keys on it")
    func hidingTheReleasePickedLastKeepsItForTheArrows() async throws {
        let selection = ImportSelection.onList(
            operations: .stub(keysBetween: { _, _, _ in
                [Self.second, Self.third]
            })
        )
        selection.select([Self.first])
        selection.edit(
            .adjust(add: [Self.second], remove: [], range: nil),
            pick: .commandClick(pressed: Self.second)
        )
        selection.edit(
            .adjust(
                add: [Self.third],
                remove: [],
                range: .init(from: Self.second, to: Self.third)
            ),
            pick: .shift(reached: Self.third)
        )
        try await Wait.until {
            selection.keys == [Self.first, Self.second, Self.third]
        }
        selection.remove([Self.third])
        #expect(selection.keys == [Self.first, Self.second])
        #expect(selection.picked?.cursor == Self.third)
    }

    @Test("a change of view keeps the release picked last")
    func aViewChangeKeepsTheReleasePickedLast() {
        let selection = ImportSelection.onList()
        selection.select([Self.first])
        selection.edit(
            .only([Self.first, Self.second]),
            pick: .shift(reached: Self.second)
        )
        selection.remove([Self.first])
        #expect(selection.picked?.cursor == Self.second)
        #expect(selection.picked?.anchor == nil)
    }
}
