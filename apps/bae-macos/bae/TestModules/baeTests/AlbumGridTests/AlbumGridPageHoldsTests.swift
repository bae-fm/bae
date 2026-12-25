import BaeKit
import BaeKitServices
import BaeKitStore
import Testing

@testable import AlbumGrid
@testable import ShotsHarness
@testable import baeTestSupport

/// The rows on screen that the album grid's list reports to its view as the
/// grid's page holds change. Core reads a window around each report.
@MainActor
@Suite("The album grid's page holds")
struct AlbumGridPageHoldsTests {
    @Test("each change of the built positions is one report of all of them")
    func eachChangeIsOneReport() async throws {
        let reports = Recorded([ClosedRange<UInt64>]())
        let fixed = BridgeListQueries<BridgeAlbumAppearance>
            .fixed([], answers: UnansweredCount())
        let list = AlbumList(
            queries: .unmarked(
                BridgeListQueries(
                    view: { shown in
                        let query = try fixed.view(shown)
                        return ListViewQuery(
                            setVisible: { rows in
                                reports.change {
                                    $0.append(rows.first...rows.last)
                                }
                                query.setVisible(rows)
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
        #expect(reports.value == [100...139])
        holds.hold(Set(120..<160), of: list)
        #expect(reports.value == [100...139, 120...159])
        // With no row held, the rows on screen are those the view opened at.
        holds.releaseAll()
        #expect(reports.value == [100...139, 120...159, 0...0])
        list.cancel()
    }
}
