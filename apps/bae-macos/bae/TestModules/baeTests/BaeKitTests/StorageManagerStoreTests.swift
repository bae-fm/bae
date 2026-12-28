import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

private let byTitle = BridgeStorageSort(
    field: .albumTitle,
    direction: .ascending
)
private let bySize = BridgeStorageSort(
    field: .totalSize,
    direction: .descending
)

/// What the Storage Manager's store opened its reads for, in order, and the
/// selections it asked each selection read about.
private final class OpenedReads: @unchecked Sendable {
    struct List: Equatable {
        let sort: BridgeStorageSort
        let filter: BridgeStorageFilter
        let search: String
    }

    /// The read for a range selected with Shift: the list it asked about,
    /// and the range's two ends.
    struct Run: Equatable {
        let list: List
        let from: String
        let to: String
    }

    private let lock = NSLock()
    private var lists: [List] = []
    private var selections: [[String]] = []
    private var selectionReads = 0
    private var idsGate: FetchGate?
    private let runs = CallLog<Run>()
    private let everyAsks = CallLog<
        (filter: BridgeStorageFilter, search: String)
    >()

    var opened: [List] { lock.withLock { lists } }
    var selected: [[String]] { lock.withLock { selections } }
    var selectionReadsOpened: Int { lock.withLock { selectionReads } }

    /// The reads of a Shift range and of Select All asked from now on wait
    /// for the gate to open.
    func holdIds() -> FetchGate {
        let gate = FetchGate()
        lock.withLock { idsGate = gate }
        return gate
    }
    var runsAsked: [Run] { runs.all }
    var allAsked: [(filter: BridgeStorageFilter, search: String)] {
        everyAsks.all
    }

    /// Record that `list` opened, and answer its reads over `rows`.
    private func openList(
        over rows: [BridgeStorageRow],
        _ list: List
    ) -> BridgeListQueries<BridgeStorageRow> {
        lock.withLock { lists.append(list) }
        return .fixed(
            rows,
            answers: UnansweredCount(),
            extra: .transfers(
                .storage(totalSize: 7, searching: !list.search.isEmpty)
            )
        )
    }

    /// Count a selection read, and answer it with `answers`.
    private func openSelection(
        answers: [Set<String>: BridgeStorageSelection]
    ) -> StorageSelectionQuery {
        lock.withLock { selectionReads += 1 }
        let fixed = StorageSelectionQuery.fixed(
            answers: UnansweredCount()
        ) { ids in
            guard let selection = answers[ids] else {
                preconditionFailure("no selection answer for \(ids)")
            }
            return selection
        }
        return StorageSelectionQuery(
            setSelected: { [self] ids in
                lock.withLock { selections.append(ids.sorted()) }
                try fixed.setSelected(ids)
            },
            values: fixed.values
        )
    }

    /// A library over `rows` whose selection read answers each set of ids
    /// with its entry in `answers`.
    func library(
        rows: [BridgeStorageRow],
        answers: [Set<String>: BridgeStorageSelection] = [[]: .nothing]
    ) -> Library {
        Library(
            storageManagerReads: StorageManagerReads(
                storageList: { [self] sort, filter, search in
                    openList(
                        over: rows,
                        List(sort: sort, filter: filter, search: search)
                    )
                },
                storageSelection: { [self] _, _ in
                    openSelection(answers: answers)
                },
                storageIdsBetween: { [self] sort, filter, search, from, to in
                    let gate = lock.withLock { idsGate }
                    let list = List(
                        sort: sort,
                        filter: filter,
                        search: search
                    )
                    runs.record(Run(list: list, from: from, to: to))
                    await gate?.pass()
                    return [from, to]
                },
                storageIds: { [self] filter, search in
                    let gate = lock.withLock { idsGate }
                    everyAsks.record((filter, search))
                    await gate?.pass()
                    return rows.map(\.id)
                },
                storageUploadQueue: {
                    .fixed(BridgeUploadQueueRun(wait: nil, paused: false))
                },
                storageDownloadQueue: {
                    .fixed(
                        BridgeReleaseQueueRun(
                            wait: nil,
                            paused: false,
                            active: "rel-1"
                        )
                    )
                },
                storageOutputQueue: { .fixed(nil) }
            )
        )
    }
}

@Suite("StorageManagerStore")
struct StorageManagerStoreTests {
    @MainActor
    @Test("a new sort, filter or search opens new reads of the list")
    func eachViewOpensItsOwnReads() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let store = StorageManagerStore(
            library: reads.library(rows: rows),
            onError: { Issue.record("Read failed: \($0)") }
        )

        store.update(filter: .all, sort: byTitle, search: "")
        try await Wait.until { store.list?.count?.rows == 3 }
        #expect(store.list?.totalSize == 7)
        #expect(store.list?.searching == false)

        store.update(filter: .all, sort: bySize, search: "")
        store.update(filter: .local, sort: bySize, search: "Album")
        try await Wait.until { store.list?.searching == true }

        #expect(
            reads.opened == [
                .init(sort: byTitle, filter: .all, search: ""),
                .init(sort: bySize, filter: .all, search: ""),
                .init(sort: bySize, filter: .local, search: "Album"),
            ]
        )
        store.cancel()
    }

    @MainActor
    @Test("the store reads each transfer queue once while the manager is open")
    func queuesAreReadOnce() async throws {
        let reads = OpenedReads()
        let store = StorageManagerStore(
            library: reads.library(rows: []),
            onError: { _ in }
        )

        store.update(filter: .all, sort: byTitle, search: "")
        try await Wait.until {
            store.uploadQueue != nil && store.downloadQueue != nil
        }
        store.update(filter: .all, sort: bySize, search: "")

        #expect(
            store.uploadQueue == BridgeUploadQueueRun(wait: nil, paused: false)
        )
        #expect(
            store.downloadQueue
                == BridgeReleaseQueueRun(
                    wait: nil,
                    paused: false,
                    active: "rel-1"
                )
        )
        #expect(store.outputQueue == nil)
        store.cancel()
    }

    @MainActor
    @Test(
        "the store offers the actions core returned for the selection, and none until core returns them"
    )
    func selectionActionsAreCoresAnswer() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let selected: Set<String> = [rows[0].id, rows[1].id]
        let store = StorageManagerStore(
            library: reads.library(
                rows: rows,
                answers: [
                    []: .nothing,
                    selected: .of(
                        [rows[0], rows[1]],
                        actions: commonActions(of: [rows[0], rows[1]])
                    ),
                ]
            ),
            onError: { _ in }
        )
        store.select(selected)
        store.update(filter: .all, sort: byTitle, search: "")
        try await Wait.until { store.list != nil }
        try await Wait.until { store.answered(for: selected) != nil }

        #expect(
            store.answered(for: selected)?.held?.actions
                == commonActions(of: [rows[0], rows[1]])
        )
        #expect(
            store.answered(for: selected.union([rows[2].id])) == nil,
            "the store has no answer for a selection that core has not answered"
        )
        #expect(
            reads.selected.last == selected.sorted(),
            "the store passes the selected releases to the selection read"
        )
        store.cancel()
    }

    @MainActor
    @Test(
        "the inspector asks about the releases selected in the list on screen"
    )
    func inspectorRequestFollowsTheListOnScreen() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let selected: Set<String> = [rows[1].id, rows[0].id]
        let store = StorageManagerStore(
            library: reads.library(
                rows: rows,
                answers: [
                    []: .nothing,
                    selected: .of(
                        [rows[0], rows[1]],
                        actions: commonActions(of: [rows[0], rows[1]])
                    ),
                ]
            ),
            onError: { Issue.record("Read failed: \($0)") }
        )
        store.select(selected)
        #expect(
            store.inspectorRequest == nil,
            "before the list shows, there is no list to ask about"
        )
        store.update(filter: .all, sort: byTitle, search: "")
        try await Wait.until { store.list != nil }
        let asked = BridgeStorageInspectorRequest(
            filter: .all,
            search: "",
            selected: selected.sorted()
        )
        #expect(store.inspectorRequest == asked)

        let byTitleList = store.list
        store.update(filter: .all, sort: bySize, search: "")
        try await Wait.until { store.list !== byTitleList }
        #expect(store.inspectorRequest == asked)
        #expect(reads.selectionReadsOpened == 1)

        let unsearched = store.list
        store.update(filter: .all, sort: bySize, search: "Album")
        #expect(
            store.inspectorRequest == asked,
            "the list on screen is still the one without a search"
        )
        try await Wait.until { store.list !== unsearched }
        #expect(
            store.inspectorRequest
                == BridgeStorageInspectorRequest(
                    filter: .all,
                    search: "Album",
                    selected: selected.sorted()
                )
        )
        store.cancel()
        #expect(store.inspectorRequest == nil)
    }

    @MainActor
    @Test(
        "a Shift range and Select All ask core about the list on screen, loaded or not"
    )
    func runAndSelectAllAskCore() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let store = StorageManagerStore(
            library: reads.library(rows: rows),
            onError: { _ in }
        )
        #expect(
            await store.idsBetween(from: rows[0].id, to: rows[2].id) == nil,
            "before the list shows, there is no list to ask about"
        )
        store.update(filter: .local, sort: bySize, search: "tide")
        try await Wait.until { store.list != nil }
        let run = await store.idsBetween(from: rows[0].id, to: rows[2].id)
        #expect(run == [rows[0].id, rows[2].id])
        #expect(
            reads.runsAsked == [
                OpenedReads.Run(
                    list: OpenedReads.List(
                        sort: bySize,
                        filter: .local,
                        search: "tide"
                    ),
                    from: rows[0].id,
                    to: rows[2].id
                )
            ]
        )
        #expect(await store.allIds() == rows.map(\.id))
        #expect(reads.allAsked.map(\.filter) == [.local])
        #expect(reads.allAsked.map(\.search) == ["tide"])
        store.cancel()
    }

    /// The fixture's stand-in for core's answer: the actions every row
    /// lists.
    private func commonActions(
        of rows: [BridgeStorageRow]
    ) -> [BridgeReleaseStorageAction] {
        rows[0].release.storageActions
            .filter { action in
                rows.allSatisfy { $0.release.storageActions.contains(action) }
            }
    }
}

/// What the reads of a range and of Select All do when the list takes another
/// sort or search text.
extension StorageManagerStoreTests {
    @MainActor
    @Test(
        "another sort ends the read of a Shift range and keeps Select All, which another search ends"
    )
    func anotherSortEndsARangeAndKeepsSelectAll() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let store = StorageManagerStore(
            library: reads.library(rows: rows),
            onError: { Issue.record("Read failed: \($0)") }
        )
        store.update(filter: .all, sort: byTitle, search: "")
        try await Wait.until { store.list != nil }

        let sorted = reads.holdIds()
        let range = Task {
            await store.idsBetween(from: rows[0].id, to: rows[2].id)
        }
        let everyRelease = Task { await store.allIds() }
        try await Wait.until {
            reads.runsAsked.count == 1 && reads.allAsked.count == 1
        }
        store.update(filter: .all, sort: bySize, search: "")
        await sorted.open()
        #expect(await range.value == nil)
        #expect(await everyRelease.value == rows.map(\.id))

        let searched = reads.holdIds()
        let beforeTheSearch = Task { await store.allIds() }
        try await Wait.until { reads.allAsked.count == 2 }
        store.update(filter: .all, sort: bySize, search: "Album")
        await searched.open()
        #expect(await beforeTheSearch.value == nil)
        store.cancel()
    }
}

extension BridgeStorageSelection {
    /// Core's answer for a selection of no releases.
    fileprivate static let nothing = BridgeStorageSelection(
        asked: [],
        held: nil
    )

    /// Core's answer when the list holds every release in `rows`, which are
    /// several: core offers `actions`.
    fileprivate static func of(
        _ rows: [BridgeStorageRow],
        actions: [BridgeReleaseStorageAction]
    ) -> BridgeStorageSelection {
        BridgeStorageSelection(
            asked: rows.map(\.id),
            held: BridgeHeldStorageSelection(
                releaseIds: rows.map(\.id),
                releaseCount: Int64(rows.count),
                sole: nil,
                actions: actions,
                cancelOnly: false
            )
        )
    }
}
