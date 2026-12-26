import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Observation
import ScratchDefaults
import Testing
import XCTest

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

private final class RecordedImportRequest: Sendable {
    private let request = Recorded<BridgeImportListRequest?>(nil)

    var last: BridgeImportListRequest? { request.value }

    func set(_ request: BridgeImportListRequest) {
        self.request.change { $0 = request }
    }
}

/// A read that waits until the test lets it answer.
private final class AppliedViewResolver: @unchecked Sendable {
    private let lock = NSLock()
    private var continuation: CheckedContinuation<Void, Never>?
    private let requested = CallLog<BridgeImportListView>()

    var requests: [BridgeImportListView] { requested.all }

    func wait(for view: BridgeImportListView) async {
        await withCheckedContinuation { continuation in
            lock.withLock { self.continuation = continuation }
            requested.record(view)
        }
    }

    func resolve() {
        let continuation = lock.withLock {
            let continuation = self.continuation
            self.continuation = nil
            return continuation
        }
        continuation?.resume()
    }
}

private func candidateItem(_ index: Int) -> BridgeImportListItem {
    let key = candidateKey(index)
    return .candidate(
        stableKey: candidateStableKey(key),
        row: BridgeTriageRow(
            candidateKey: key,
            folderName: "Release \(index)",
            watchedFolderPath: Data("/library".utf8),
            actionable: true,
            placement: .skipped,
            live: PreviewData.triageLive([]),
            cover: nil,
            importStatus: nil,
            metadataProvenance: nil,
            reading: .unidentified
        ),
        group: nil
    )
}

private func candidateKey(_ index: Int) -> Data {
    Data("/library/release-\(index)".utf8)
}

/// A list key for the row of the folder `key` names, spelled the way core
/// spells one: the key's bytes in hex.
private func candidateStableKey(_ key: Data) -> String {
    "candidate:" + key.map { String(format: "%02x", $0) }.joined()
}

/// The import tab picks its pane before drawing one, so a failed first window
/// read has to reach it as `initialLoadError`.
@MainActor
@Suite("Import list slot read failures")
struct ImportListSlotTests {
    @Test("sort choices update the view and survive recreating the slot")
    func sortPreferenceReconfiguresAndPersists() async throws {
        let defaults = ScratchDefaults()
        let requests = RecordedImportRequest()
        func makeSlot() -> ImportListSlot {
            ImportListSlot(
                importStore: ImportStore(),
                uiStore: UiStore(),
                selection: ImportSelection(),
                defaults: defaults,
                makeHandle: {
                    .stub(queries: { request in
                        requests.set(request)
                        return ImportListHandle.fixed(items: [], tab: .pending)
                            .queries(request)
                    })
                }
            )
        }
        let slot = makeSlot()
        #expect(slot.sortOrder == .newestFirst)
        slot.startLoad()
        try await Wait.until { slot.list != nil }
        #expect(requests.last?.view.order == .newestFirst)

        for order: BridgeImportListOrder in [
            .oldestFirst, .pathDescending, .pathAscending, .newestFirst,
        ] {
            slot.setSortOrder(order)
            #expect(slot.sortOrder == order)
            try await Wait.until { requests.last?.view.order == order }
            let reopened = makeSlot()
            #expect(reopened.sortOrder == order)
            reopened.startLoad()
            try await Wait.until { reopened.list != nil }
            #expect(requests.last?.view.order == order)
        }
    }

    @Test("a failed first window becomes the slot's failure and an alert")
    func aFailedFirstWindowIsSurfaced() async throws {
        let uiStore = UiStore()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: { .failing() }
        )

        #expect(slot.loadFailure == nil)
        #expect(uiStore.lastError == nil)

        slot.startLoad()
        try await Wait.until { slot.loadFailure != nil }

        #expect(slot.loadFailure != nil)
        // The same failure is raised as the global alert.
        #expect(uiStore.lastError != nil)
    }

    /// A list's rows can answer before its count, and a read can fail between
    /// the two.
    @Test("a first read that fails before its count answers is surfaced")
    func aFirstReadThatFailsBeforeItsCountIsSurfaced() async throws {
        let view = BridgeListQueries<BridgeImportListItem>
            .failing(
                BridgeError.Diagnostic(category: .database, detail: "locked"),
                after: 1,
                of: (0..<2).map(candidateItem),
                answers: UnansweredCount()
            )
            .view
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(queries: { _ in
                    BridgeListQueries(
                        view: view,
                        count: {
                            PulledValues(
                                read: { try await Task.neverAnswers() },
                                cancel: {}
                            )
                        }
                    )
                })
            }
        )

        slot.startLoad()

        try await Wait.until { slot.loadFailure != nil }
    }

    /// A task that scrolls the list ends with it, and the bridge's calls throw
    /// `CancellationError`. That is no failure: no alert, no failure state, and
    /// the next change does not build the list again
    /// (`sourceFailed` stays false).
    @Test("a cancelled read is neither an alert nor a failed list")
    func aCancelledReadIsNotAFailure() async throws {
        let uiStore = UiStore()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: { throw CancellationError() }
        )
        slot.startLoad()
        // The reveal waits for the read, and fails once the read has ended
        // without a list.
        await #expect(throws: ImportListSlotError.noList) {
            try await slot.revealFirstIdentifying()
        }
        // A reveal asked for after that has no read to wait for.
        await #expect(throws: ImportListSlotError.noList) {
            try await slot.revealFirstIdentifying()
        }
        #expect(uiStore.lastError == nil)
        #expect(slot.loadFailure == nil)

        #expect(!slot.sourceFailed)
    }

    /// The slot follows the candidate core says the count waits on.
    @Test("going to the first identifying candidate follows core's answer")
    func revealFirstIdentifyingFollowsCoresAnswer() async throws {
        let uiStore = UiStore()
        uiStore.setImportCandidateTab(.done)
        uiStore.setImportCandidateFilterText("hidden")
        let target = candidateKey(61)
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    revealCandidate: { request, _ in
                        BridgeImportListReveal.fixed(
                            from: request,
                            on: .pending,
                            at: 61
                        )
                    },
                    firstIdentifyingCandidate: { _ in target }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }

        let revealed = try await slot.revealFirstIdentifying()

        #expect(revealed?.candidateKey == target)
        #expect(revealed?.position == 61)
        #expect(uiStore.importCandidateTab == .pending)
        #expect(uiStore.importCandidateFilterText.isEmpty)
        #expect(slot.list?.idAt(61) == candidateStableKey(target))
    }

    @Test("nothing identifying reveals nothing")
    func revealFirstIdentifyingWithNothingIdentifying() async throws {
        let uiStore = UiStore()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    revealCandidate: { _, _ in
                        Issue.record("nothing to reveal")
                        return nil
                    }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }

        #expect(try await slot.revealFirstIdentifying() == nil)
    }

    /// A view change and a fold each send core the request before, the
    /// request after and the selected keys, and remove from the selection the
    /// keys core returns.
    @Test("a view change and a fold take out the selected rows they hide")
    func viewChangesAndFoldsTakeOutWhatTheyHide() async throws {
        let first = candidateKey(1)
        let second = candidateKey(2)
        let third = candidateKey(3)
        let sent = CallLog<Set<Data>>()
        let selection = ImportSelection()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: selection,
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<5).map(candidateItem),
                    viewChange: { before, after, selected, _ in
                        sent.record(Set(selected))
                        return before.view.tab != after.view.tab
                            ? BridgeImportListViewChange(
                                opening: .top,
                                left: [first]
                            )
                            : BridgeImportListViewChange(
                                opening: .inPlace(position: nil),
                                left: [second]
                            )
                    }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list != nil }
        selection.select([first, second, third])

        slot.setTab(.done)
        try await Wait.until { selection.keys == [second, third] }
        slot.setAllGroupsExpanded(false)
        try await Wait.until { selection.keys == [third] }
        #expect(sent.all == [[first, second, third], [second, third]])
    }

    /// Folds are the slot's: each fold opens the list under a request that
    /// holds the folded groups, and folding every group folds every group,
    /// the ones Found gains later included.
    @Test("folding a group reads the list under the groups it folds")
    func foldingReadsTheListUnderItsFolds() async throws {
        let folds = CallLog<String>()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    viewChange: { _, after, _, _ in
                        folds.record(described(after.folds))
                        return BridgeImportListViewChange(
                            opening: .inPlace(position: nil),
                            left: []
                        )
                    }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list != nil }

        slot.setGroupExpanded(boxGroup, false)
        try await Wait.until { folds.all.count == 1 }
        slot.setGroupExpanded(boxGroup, true)
        try await Wait.until { folds.all.count == 2 }
        slot.setAllGroupsExpanded(false)
        try await Wait.until { folds.all.count == 3 }

        #expect(folds.all == ["only Box", "only ", "all but "])
    }
}

/// The folds as a test reads them: which kind, and the folders it names.
private func described(_ folds: BridgeImportListFolds) -> String {
    let (kind, groups) =
        switch folds {
        case .only(let groups): ("only", groups)
        case .allBut(let groups): ("all but", groups)
        }
    let folders = groups.map {
        String(bytes: $0.relativeFolder, encoding: .utf8) ?? "not UTF-8"
    }
    return "\(kind) \(folders.joined(separator: ","))"
}

/// The group a test folds.
private let boxGroup = BridgeFolderReleaseDecisionKey(
    watchedFolderPath: Data("/library".utf8),
    relativeFolder: Data("Box".utf8)
)

/// A view change: the read of where it opens, the list read after it and the
/// rows the table shows.
@MainActor
@Suite("Import list slot view changes")
struct ImportListSlotViewChangeTests {
    /// Another tab is another request: until core answers where it opens and
    /// the list read under it has its rows and count, the slot keeps the
    /// previous tab's list on screen.
    @Test("the sidebar keeps the previous list until the new tab's list reads")
    func aNewTabKeepsThePreviousListUntilItsOwnReads() async throws {
        let delivery = AppliedViewResolver()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<3).map(candidateItem),
                    viewChange: { _, request, _, _ in
                        await delivery.wait(for: request.view)
                        return BridgeImportListViewChange(
                            opening: .top,
                            left: []
                        )
                    }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list != nil }
        let previous = slot.list

        slot.setTab(.done)
        try await Wait.until { !delivery.requests.isEmpty }
        #expect(delivery.requests.last?.tab == .done)
        #expect(slot.list === previous)
        #expect(slot.current?.request.view.tab == .pending)

        delivery.resolve()
        try await Wait.until { slot.current?.request.view.tab == .done }
        #expect(slot.list !== previous)
    }

    /// Core returns the row where a view opens; the slot reads the new list
    /// from there, sends the row as an opening and takes it as the person's
    /// place.
    @Test("a view change opens its list at the row core returns")
    func aViewChangeOpensAtItsOpening() async throws {
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    viewChange: { _, _, _, _ in
                        BridgeImportListViewChange(
                            opening: .at(position: 60),
                            left: []
                        )
                    }
                )
            }
        )
        let opened = CallLog<Int>()
        let listening = slot.openings.sink { opened.record($0) }
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }
        #expect(opened.all == [0])

        slot.setTab(.done)
        try await Wait.until {
            slot.current?.request.view.tab == .done
                && opened.all == [0, 60]
        }

        #expect(slot.place?.drawn.row == 60)
        #expect(slot.list?.row(at: 60) != nil)
        #expect(slot.list?.row(at: 0) == nil)
        listening.cancel()
    }

    /// Core keeps the person's place for another order, and the slot sends
    /// no opening: the place stays the same while the table draws the rows in
    /// the new order.
    @Test("another order opens the list in place")
    func anotherOrderOpensNothing() async throws {
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    viewChange: { before, after, _, _ in
                        #expect(before.view.order != after.view.order)
                        return BridgeImportListViewChange(
                            opening: .inPlace(position: nil),
                            left: []
                        )
                    }
                )
            }
        )
        let opened = CallLog<Int>()
        let listening = slot.openings.sink { opened.record($0) }
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }
        let place = ImportListPlace(
            row: .atPosition,
            drawn: DrawnListPlace(row: 30, movedSince: 0),
            offset: 4
        )
        slot.place = place

        slot.setSortOrder(.oldestFirst)
        try await Wait.until {
            slot.current?.request.view.order == .oldestFirst
        }

        #expect(opened.all == [0])
        #expect(slot.place == place)
        listening.cancel()
    }

    /// The slot reads the list under the entry the person chose, and keeps it
    /// as the sidebar's own.
    @Test("a chosen entry narrows the view")
    func aChosenEntryNarrowsTheView() async throws {
        let requests = RecordedImportRequest()
        let uiStore = UiStore()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(queries: { request in
                    requests.set(request)
                    return ImportListHandle.fixed(items: [], tab: .pending)
                        .queries(request)
                })
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list != nil }
        #expect(requests.last?.view.pendingFilter == BridgePendingFilter.all)

        slot.setPendingFilter(.needsYou)
        try await Wait.until {
            requests.last?.view.pendingFilter == BridgePendingFilter.needsYou
        }
        #expect(uiStore.importCandidatePendingFilter == .needsYou)

        slot.setPendingFilter(.all)
        try await Wait.until {
            requests.last?.view.pendingFilter == BridgePendingFilter.all
        }
        #expect(uiStore.importCandidatePendingFilter == .all)
    }

    @Test("a view change keeps the import list busy until the new list appears")
    func countsPendingViewChange() async throws {
        let line = OwedAnswers()
        let answered = Recorded(false)
        let (gate, release) = AsyncStream<Void>.makeStream()
        defer {
            release.finish()
            line.close()
        }
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            unanswered: line.unanswered,
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    queries: { request in
                        let shown =
                            request.view.pendingFilter == .all ? [0, 1] : [1]
                        return
                            ImportListHandle.fixed(
                                items: shown.map(candidateItem),
                                tab: .pending
                            )
                            .queries(request)
                    },
                    viewChange: { _, _, _, _ in
                        let change = try await line.call("viewChange") {
                            BridgeImportListViewChange(opening: .top, left: [])
                        }
                        answered.change { $0 = true }
                        for await _ in gate { break }
                        return change
                    }
                )
            }
        )
        slot.startLoad()
        try await Wait.until {
            slot.list?.count?.rows == 2 && line.unanswered.pendingWork == 0
        }
        let previous = try #require(slot.list)
        #expect(try FakeSettling.unsettled(line: line, windowWork: nil) == nil)

        slot.setPendingFilter(.needsYou)
        #expect(try FakeSettling.unsettled(line: line, windowWork: nil) != nil)
        try await Wait.until {
            line.owed == 1 && line.unanswered.commandsRunning == 0
        }
        #expect(try FakeSettling.unsettled(line: line, windowWork: nil) != nil)
        try await Wait.until { answered.value }
        #expect(line.isSettled)
        #expect(slot.list === previous)
        #expect(try FakeSettling.unsettled(line: line, windowWork: nil) != nil)

        release.finish()
        try await Wait.until {
            slot.current?.request.view.pendingFilter == .needsYou
        }
        #expect(slot.list?.idAt(0) == candidateItem(1).id)
        #expect(slot.list?.count?.rows == 1)
        #expect(try FakeSettling.unsettled(line: line, windowWork: nil) == nil)
    }
}

final class CandidatePlacementNavigationTests: XCTestCase {
    /// The slot asks core to reveal the candidate from the list it shows,
    /// and shows the request core answers with: the candidate's tab, the
    /// filters cleared, the list opened at the candidate.
    @MainActor
    func testRevealShowsTheRequestCoreAnswers() async throws {
        let uiStore = UiStore()
        uiStore.setImportCandidateTab(.pending)
        uiStore.setImportCandidateFilterText("hidden")
        let targetKey = candidateKey(61)
        let delivery = AppliedViewResolver()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    revealCandidate: { request, _ in
                        await delivery.wait(for: request.view)
                        return BridgeImportListReveal.fixed(
                            from: request,
                            on: .done,
                            at: 61
                        )
                    }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }
        let outcome = CandidateRevealOutcome()
        Task {
            outcome.position = try? await slot.revealCandidate(targetKey)
        }
        try await Wait.until { !delivery.requests.isEmpty }

        XCTAssertEqual(delivery.requests.first?.tab, .pending)
        XCTAssertEqual(delivery.requests.first?.filterText, "hidden")
        XCTAssertNil(outcome.position)

        delivery.resolve()
        try await Wait.until { outcome.position != nil }

        XCTAssertEqual(outcome.position, 61)
        XCTAssertEqual(uiStore.importCandidateTab, .done)
        XCTAssertTrue(uiStore.importCandidateFilterText.isEmpty)
        XCTAssertEqual(slot.current?.request.view.tab, .done)
        XCTAssertEqual(
            slot.list?.idAt(61),
            candidateStableKey(targetKey)
        )
    }
}

extension CandidatePlacementNavigationTests {
    @MainActor
    func testRevealOfACandidateTheViewNoLongerShowsGoesNowhere() async throws {
        let uiStore = UiStore()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    revealCandidate: { _, _ in nil }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }

        let position = try await slot.revealCandidate(candidateKey(61))

        XCTAssertNil(position)
    }

    /// The person's next action cancels a reveal on its way: the slot then
    /// shows no other view and selects nothing.
    @MainActor
    func testACancelledRevealChangesNothing() async throws {
        let uiStore = UiStore()
        uiStore.setImportCandidateTab(.pending)
        let selection = ImportSelection()
        let delivery = AppliedViewResolver()
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: selection,
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    revealCandidate: { request, _ in
                        await delivery.wait(for: request.view)
                        return BridgeImportListReveal.fixed(
                            from: request,
                            on: .done,
                            at: 61
                        )
                    }
                )
            }
        )
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }
        let reveal = Task { try await slot.revealCandidate(candidateKey(61)) }
        try await Wait.until { !delivery.requests.isEmpty }

        reveal.cancel()
        delivery.resolve()
        let position = try await reveal.value

        XCTAssertNil(position)
        XCTAssertEqual(slot.current?.request.view.tab, .pending)
        XCTAssertEqual(uiStore.importCandidateTab, .pending)
        XCTAssertTrue(selection.keys.isEmpty)
    }

    /// A navigation can ask for a candidate before the slot has read its
    /// first list: the reveal waits for that list, then lands. The test asks
    /// before it first suspends, so the read has not run yet.
    @MainActor
    func testARevealAskedBeforeTheFirstListLandsOnceTheListDoes() async throws {
        let uiStore = UiStore()
        uiStore.setImportCandidateTab(.pending)
        let selection = ImportSelection()
        let target = candidateKey(61)
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: selection,
            defaults: ScratchDefaults(),
            makeHandle: {
                .stub(
                    items: (0..<80).map(candidateItem),
                    revealCandidate: { request, _ in
                        BridgeImportListReveal.fixed(
                            from: request,
                            on: .done,
                            at: 61
                        )
                    },
                    firstIdentifyingCandidate: { _ in target }
                )
            }
        )
        slot.startLoad()
        let revealed = try await slot.revealFirstIdentifying()

        XCTAssertEqual(revealed?.position, 61)
        XCTAssertEqual(slot.current?.request.view.tab, .done)
        XCTAssertEqual(selection.keys, [target])
    }

    /// A newer read takes the place of the one a reveal waits for, so the
    /// reveal waits for the newer one too.
    @MainActor
    func testARevealWaitsForTheReadThatReplacedItsOwn() async throws {
        let target = candidateKey(61)
        var reads = 0
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: {
                reads += 1
                // The first read ends only once a newer one replaces it.
                if reads == 1 { try await Task.neverAnswers() }
                return .stub(
                    items: (0..<80).map(candidateItem),
                    revealCandidate: { request, _ in
                        BridgeImportListReveal.fixed(
                            from: request,
                            on: .done,
                            at: 61
                        )
                    },
                    firstIdentifyingCandidate: { _ in target }
                )
            }
        )
        slot.startLoad()
        // Runs once this test suspends, which it first does to wait for the
        // read.
        Task { slot.startLoad() }
        let revealed = try await slot.revealFirstIdentifying()

        XCTAssertEqual(revealed?.position, 61)
    }

    /// A reveal with no list to show it in, because the slot never started
    /// reading one, fails rather than reading as a candidate no tab lists.
    @MainActor
    func testARevealWithNoListFails() async {
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: { .stub(items: []) }
        )

        do {
            _ = try await slot.revealCandidate(candidateKey(61))
            XCTFail("the reveal had no list to land in")
        }
        catch ImportListSlotError.noList {}
        catch {
            XCTFail("unexpected error: \(error)")
        }
    }
}

@MainActor
@Observable
private final class CandidateRevealOutcome {
    var position: Int?
}

/// The order the import list was last sorted by, as the slot reads it back.
@MainActor
@Suite("Import list slot saved order")
struct ImportListSlotSavedOrderTests {
    @Test("a saved order that doesn't decode sorts newest first")
    func unreadableSortPreference() throws {
        let defaults = ScratchDefaults()
        defaults.set("oldestFirst", forKey: "importCandidateSortOrder")

        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: UiStore(),
            selection: ImportSelection(),
            defaults: defaults,
            makeHandle: { .failing() }
        )

        #expect(slot.sortOrder == .newestFirst)
    }
}
