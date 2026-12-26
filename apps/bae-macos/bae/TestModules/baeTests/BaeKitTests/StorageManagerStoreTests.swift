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
    private var selectionGate: FetchGate?
    private var failsSelectionReads = false
    private var idsGate: FetchGate?
    private let runs = CallLog<Run>()
    private let everyAsks = CallLog<
        (filter: BridgeStorageFilter, search: String)
    >()

    var opened: [List] { lock.withLock { lists } }
    var selected: [[String]] { lock.withLock { selections } }
    var selectionReadsOpened: Int { lock.withLock { selectionReads } }

    /// Each selection read opened from now on answers once the gate opens.
    func holdSelectionAnswers() -> FetchGate {
        let gate = FetchGate()
        lock.withLock { selectionGate = gate }
        return gate
    }

    /// Each selection read opened from now on fails its first read.
    func failSelectionReads() {
        lock.withLock { failsSelectionReads = true }
    }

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
        let (fails, gate) = lock.withLock {
            selectionReads += 1
            return (failsSelectionReads, selectionGate)
        }
        if fails { return .failingOnce() }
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
            values: PulledValues(
                read: {
                    await gate?.pass()
                    return try await fixed.values.next()
                },
                cancel: { try await fixed.values.cancel() }
            )
        )
    }

    /// A library over `rows` whose selection read answers each set of ids
    /// with its entry in `answers`, and under a search with its entry in
    /// `searched`.
    func library(
        rows: [BridgeStorageRow],
        answers: [Set<String>: BridgeStorageSelection] = [[]: .nothing],
        searched: [Set<String>: BridgeStorageSelection] = [[]: .nothing]
    ) -> Library {
        Library(
            storageManagerReads: StorageManagerReads(
                storageList: { [self] sort, filter, search in
                    openList(
                        over: rows,
                        List(sort: sort, filter: filter, search: search)
                    )
                },
                storageSelection: { [self] _, search in
                    openSelection(
                        answers: search.isEmpty ? answers : searched
                    )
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
            store.soleRelease == nil,
            "when the list holds two of the selected releases, the store has no sole release"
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
    @Test("the inspector's release is the one release the list holds")
    func soleReleaseIsCoresAnswer() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let store = StorageManagerStore(
            library: reads.library(
                rows: rows,
                answers: [
                    []: .nothing,
                    [rows[0].id]: .of(
                        [rows[0]],
                        actions: rows[0].release.storageActions,
                        sole: BridgeStorageSoleRelease(
                            releaseId: rows[0].id,
                            albumTitle: rows[0].album.title
                        )
                    ),
                    [rows[0].id, rows[1].id]: .of(
                        [rows[0], rows[1]],
                        actions: commonActions(of: [rows[0], rows[1]])
                    ),
                ]
            ),
            onError: { _ in }
        )
        store.update(filter: .all, sort: byTitle, search: "")
        store.select([rows[0].id])
        try await Wait.until { store.soleRelease == rows[0].id }

        store.select([rows[0].id, rows[1].id])
        try await Wait.until {
            store.answered(for: [rows[0].id, rows[1].id]) != nil
        }
        #expect(store.soleRelease == nil)
        store.cancel()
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

/// What the inspector's release and the reads of a range and of Select All do
/// when the list takes another sort or search text.
extension StorageManagerStoreTests {
    @MainActor
    @Test(
        "the inspector's release stays through a sort, and through a search until core answers"
    )
    func soleReleaseStaysThroughASortAndASearch() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let store = StorageManagerStore(
            library: reads.library(
                rows: rows,
                answers: [
                    []: .nothing,
                    [rows[0].id]: .of(
                        [rows[0]],
                        actions: rows[0].release.storageActions,
                        sole: BridgeStorageSoleRelease(
                            releaseId: rows[0].id,
                            albumTitle: rows[0].album.title
                        )
                    ),
                ],
                searched: [
                    [rows[0].id]: BridgeStorageSelection(
                        asked: [rows[0].id],
                        held: nil
                    )
                ]
            ),
            onError: { Issue.record("Read failed: \($0)") }
        )
        store.update(filter: .all, sort: byTitle, search: "")
        store.select([rows[0].id])
        try await Wait.until { store.soleRelease == rows[0].id }

        let byTitleList = store.list
        store.update(filter: .all, sort: bySize, search: "")
        try await Wait.until { store.list !== byTitleList }
        #expect(reads.selectionReadsOpened == 1)
        #expect(store.soleRelease == rows[0].id)

        let searched = reads.holdSelectionAnswers()
        let unsearched = store.list
        store.update(filter: .all, sort: bySize, search: "Album")
        try await Wait.until { store.list !== unsearched }
        #expect(reads.selectionReadsOpened == 2)
        #expect(store.soleRelease == rows[0].id)
        #expect(store.answered(for: [rows[0].id]) == nil)

        await searched.open()
        try await Wait.until { store.answered(for: [rows[0].id]) != nil }
        #expect(store.soleRelease == nil)
        store.cancel()
    }

    @MainActor
    @Test(
        "the inspector drops its release when the read about a new search fails"
    )
    func aFailedSelectionReadDropsTheSoleRelease() async throws {
        let reads = OpenedReads()
        let rows = Array(PreviewData.storageRows.prefix(3))
        let failures = CallLog<String>()
        let store = StorageManagerStore(
            library: reads.library(
                rows: rows,
                answers: [
                    []: .nothing,
                    [rows[0].id]: .of(
                        [rows[0]],
                        actions: rows[0].release.storageActions,
                        sole: BridgeStorageSoleRelease(
                            releaseId: rows[0].id,
                            albumTitle: rows[0].album.title
                        )
                    ),
                ]
            ),
            onError: { failures.record("\($0)") }
        )
        store.update(filter: .all, sort: byTitle, search: "")
        store.select([rows[0].id])
        try await Wait.until { store.soleRelease == rows[0].id }

        reads.failSelectionReads()
        store.update(filter: .all, sort: byTitle, search: "Album")
        try await Wait.until { failures.all.count == 1 }

        #expect(store.soleRelease == nil)
        store.cancel()
    }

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

/// A selection read that failed, in the store's tests.
private struct SelectionReadFailure: Error {}

extension StorageSelectionQuery {
    /// A selection read whose first read fails, and which then ends.
    fileprivate static func failingOnce() -> StorageSelectionQuery {
        let pulls = CallLog<String>()
        return StorageSelectionQuery(
            setSelected: { _ in },
            values: PulledValues(read: {
                pulls.record("pull")
                if pulls.all.count == 1 { throw SelectionReadFailure() }
                throw BridgeError.Cancelled
            })
        )
    }
}

extension BridgeStorageSelection {
    /// Core's answer for a selection of no releases.
    fileprivate static let nothing = BridgeStorageSelection(
        asked: [],
        held: nil
    )

    /// Core's answer when the list holds every release in `rows`: core
    /// offers `actions` and names `sole`, with its album's title, as the one
    /// release when the selection has only one.
    fileprivate static func of(
        _ rows: [BridgeStorageRow],
        actions: [BridgeReleaseStorageAction],
        sole: BridgeStorageSoleRelease? = nil
    ) -> BridgeStorageSelection {
        BridgeStorageSelection(
            asked: rows.map(\.id),
            held: BridgeHeldStorageSelection(
                releaseIds: rows.map(\.id),
                releaseCount: Int64(rows.count),
                sole: sole,
                actions: actions,
                cancelOnly: false
            )
        )
    }
}
