import BaeKit
import BaeKitServices
import BaeKitStore
import Testing

@testable import AlbumGrid
@testable import ShotsHarness
@testable import baeTestSupport

/// The rows on screen that the album grid's list reports to its view while
/// the grid's page holds start. Core reads a window around each report.
@MainActor
@Suite("The album grid's page holds")
struct AlbumGridPageHoldsTests {
    @Test("holds start in position order, so no report starts further down")
    func holdsStartInPositionOrder() async throws {
        let reports = Recorded([ClosedRange<UInt64>]())
        let fixed = BridgeListQueries<BridgeAlbumAppearance>
            .fixed([], answers: UnansweredCount())
        let list = AlbumList(
            queries: .unmarked(
                BridgeListQueries(
                    view: { first, last in
                        let query = try fixed.view(first, last)
                        return ListViewQuery(
                            setVisible: { first, last in
                                reports.change { $0.append(first...last) }
                                query.setVisible(first, last)
                            },
                            values: query.values
                        )
                    },
                    count: fixed.count
                )
            ),
            onError: { Issue.record("List failed: \($0)") }
        )
        await list.loadInitial()
        let holds = AlbumGridPageHolds()

        holds.hold(Set(100..<140), of: list)
        try await Wait.until { reports.value.last?.upperBound == 139 }

        #expect(reports.value == (100..<140).map { 100...UInt64($0) })
        holds.releaseAll()
        list.cancel()
    }
}
