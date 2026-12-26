import BaeKit
import BaeKitServices
import BaeKitStore
import ScratchDefaults
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

/// The filter field shows core's count only beside the filter that the slot
/// opened its list under, so the field never shows a count for other text or
/// another entry.
@MainActor
@Suite("The filter field's count")
struct NarrowedCountTests {
    /// A count that keeps 7 of 84 rows, or `shown` of them.
    private nonisolated static func count(_ shown: UInt32 = 7)
        -> LibraryListCount
    {
        LibraryListCount(
            rows: UInt64(shown),
            items: UInt64(shown),
            extra: .importing(
                narrowed: BridgeNarrowedCount(shown: shown, total: 84),
                tabs: BridgeTriageTabCounts(pending: 84, done: 0, skipped: 0)
            )
        )
    }

    /// A slot that read its list under the filter text `melv`, and the feeds
    /// its lists' counts answer from, the newest list's last. A list under
    /// `mel` counts 9 rows, and any other 7.
    private func slot() async throws -> (
        slot: ImportListSlot,
        counts: Recorded<[ImportFeed<LibraryListCount>]>
    ) {
        let uiStore = UiStore()
        uiStore.setImportCandidateFilterText("melv")
        let counts = Recorded<[ImportFeed<LibraryListCount>]>([])
        let rows = BridgeListQueries<BridgeImportListItem>
            .fixed(
                [],
                answers: UnansweredCount()
            )
        let handle = ImportListHandle.stub(
            queries: { request in
                BridgeListQueries(
                    view: rows.view,
                    count: {
                        let feed = ImportFeed<LibraryListCount>()
                        feed.emit(
                            Self.count(
                                request.view.filterText == "mel" ? 9 : 7
                            )
                        )
                        counts.change { $0.append(feed) }
                        return PulledValues(read: { try await feed.next() })
                    }
                )
            }
        )
        let slot = ImportListSlot(
            importStore: ImportStore(),
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: { handle }
        )
        slot.startLoad()
        try await Wait.until { slot.narrowedCount != nil }
        return (slot, counts)
    }

    @Test("a count stands beside the filter it was counted under")
    func aCountForTheFilterShown() async throws {
        let slot = try await slot().slot
        #expect(
            slot.narrowedCount == BridgeNarrowedCount(shown: 7, total: 84)
        )
    }

    @Test("other text shows no count until its list answers")
    func aCountForOtherTextIsNot() async throws {
        let slot = try await slot().slot
        slot.setFilterText("mel")
        #expect(slot.narrowedCount == nil)
        try await Wait.until { slot.narrowedCount != nil }
        #expect(
            slot.narrowedCount == BridgeNarrowedCount(shown: 9, total: 84)
        )
    }

    @Test("another filter entry shows no count until its list answers")
    func aCountForAnotherEntryIsNot() async throws {
        let slot = try await slot().slot
        slot.setPendingFilter(.needsYou)
        #expect(slot.narrowedCount == nil)
    }

    @Test("a new count of the list on screen changes the count shown")
    func aNewCountOfTheListShown() async throws {
        let (slot, counts) = try await slot()
        try #require(counts.value.last).emit(Self.count(8))
        try await Wait.until { slot.narrowedCount?.shown == 8 }
    }
}
