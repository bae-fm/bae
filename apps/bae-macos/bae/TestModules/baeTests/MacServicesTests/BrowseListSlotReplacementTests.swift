import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import ScratchDefaults
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

private let refusal = BridgeError.Diagnostic(
    category: .database,
    detail: "locked"
)

/// Reads core answers.
private let answering = BridgeListQueries<BridgeAlbum>
    .fixed([], answers: UnansweredCount())

/// Reads core refuses.
private let refused = BridgeListQueries<BridgeAlbum>(
    view: { _, _ in throw refusal },
    count: { throw refusal }
)

/// Reads whose view core refuses and whose count stays unanswered until the
/// list ends it, which `ended` records.
private func unanswered(
    ended: Recorded<Bool>
) -> BridgeListQueries<BridgeAlbum> {
    BridgeListQueries(
        view: { _, _ in throw refusal },
        count: {
            let count = Feed<LibraryListCount>()
            return PulledValues(
                read: { try await count.next() },
                cancel: { ended.change { $0 = true } }
            )
        }
    )
}

/// The list a slot shows while the list of another order loads.
@MainActor
@Suite("Browse list slot order change")
struct BrowseListSlotReplacementTests {
    private static let defaultCriterion = BridgeSortCriterion(
        field: .dateAdded,
        direction: .descending
    )

    /// A slot each of whose lists reads what `reads` holds as the slot makes
    /// it.
    private func makeSlot(
        _ reads: Recorded<BridgeListQueries<BridgeAlbum>>,
        reportingTo failures: FailureRecorder
    ) -> BrowseListSlot<PaginatedList<BridgeAlbum>, BridgeSortCriterion> {
        BrowseListSlot(
            defaults: ScratchDefaults(),
            defaultsKey: "sortCriteria",
            defaultCriterion: Self.defaultCriterion,
            makeList: { _ in
                PaginatedList(
                    queries: reads.value,
                    onError: { failures.record($0) }
                )
            }
        )
    }

    @Test(
        "a shown list stays while the next one waits for its reads, and another order cancels the waiting one"
    )
    func shownListStays() async throws {
        let reads = Recorded(answering)
        let failures = FailureRecorder()
        let slot = makeSlot(reads, reportingTo: failures)
        await slot.ensureLoaded()
        let first = try #require(slot.list)

        let ended = Recorded(false)
        reads.change { $0 = unanswered(ended: ended) }
        slot.addSortCriterion(.artist)
        try await Wait.until { !failures.reportedFailures().isEmpty }
        #expect(slot.list === first)
        #expect(slot.shown?.sortCriteria == [Self.defaultCriterion])

        reads.change { $0 = answering }
        slot.addSortCriterion(.year)
        try await Wait.until {
            slot.shown?.sortCriteria == slot.sortCriteria && ended.value
        }
        #expect(slot.list !== first)
    }

    @Test(
        "a shown list whose first read failed gives way to the next list though that fails too"
    )
    func failedListGivesWay() async throws {
        let reads = Recorded(refused)
        let failures = FailureRecorder()
        let slot = makeSlot(reads, reportingTo: failures)
        await slot.ensureLoaded()
        let first = try #require(slot.list)
        #expect(first.initialLoadError != nil)

        slot.addSortCriterion(.artist)
        try await Wait.until {
            slot.shown?.sortCriteria == slot.sortCriteria
        }
        #expect(slot.list !== first)
        #expect(slot.list?.initialLoadError != nil)
        #expect(failures.reportedFailures().isEmpty)
    }
}
