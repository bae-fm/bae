import BaeKit
import BaeKitServices
import BaeKitStore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A list whose rows and count a test changes, each on its own, as core's two
/// reads of a list answer in either order.
@MainActor
final class ChangingList<Row: Identifiable & Sendable & Equatable>
where Row.ID: Sendable {
    let list: PaginatedList<Row>
    /// Each report of the rows on screen, in order.
    let reports: Recorded<[BridgeRowsOnScreen]>
    private let rowAnswers: Feed<ListViewDelivery<Row>>
    private let countAnswers: Feed<LibraryListCount>
    private let row: (String) -> Row
    private var rows: [Row]
    private var delivered: ListViewDelivery<Row>
    private var counted: Int

    /// The list of the rows `row` makes of `ids`.
    init(_ ids: [String], row: @escaping (String) -> Row) {
        let rowAnswers = Feed<ListViewDelivery<Row>>()
        let countAnswers = Feed<LibraryListCount>()
        let reports = Recorded<[BridgeRowsOnScreen]>([])
        self.reports = reports
        self.rowAnswers = rowAnswers
        self.countAnswers = countAnswers
        self.row = row
        rows = ids.map(row)
        delivered = Self.delivery(rows, window: ids.indices)
        counted = ids.count
        list = PaginatedList(
            queries: BridgeListQueries(
                view: { _ in
                    ListViewQuery(
                        setVisible: { rows in
                            reports.change { $0.append(rows) }
                        },
                        values: PulledValues(read: {
                            ListViewAnswer(window: try await rowAnswers.next())
                        })
                    )
                },
                count: { PulledValues(read: { try await countAnswers.next() }) }
            ),
            onError: { Issue.record("List failed: \($0)") }
        )
        rowAnswers.emit(delivered)
        countAnswers.emit(Self.count(counted))
    }

    func load() async {
        await list.loadInitial()
        await list.waitForCount()
    }

    /// Deliver the rows of `ids`, and how far they moved the row that the list
    /// last reported on top, which core follows.
    func deliver(_ ids: [String]) {
        var movedBy = 0
        if let shown = reports.value.last, shown.keepsTopRow {
            movedBy = ListViewDelivery.movedTopRow(
                at: shown.positions.lowerBound,
                from: rows,
                to: ids.map(row)
            )
        }
        deliver(ids, window: ids.indices, topRowMovedBy: movedBy)
    }

    /// Deliver the rows of `ids` at the positions `window`, as core's window
    /// of the list has them, and how far core moved the kept row.
    func deliver(
        _ ids: [String],
        window: Range<Int>,
        topRowMovedBy: Int = 0
    ) {
        rows = ids.map(row)
        delivered = Self.delivery(
            rows,
            window: window,
            topRowMovedBy: topRowMovedBy
        )
        rowAnswers.emit(delivered)
    }

    func count(_ rows: Int) {
        counted = rows
        countAnswers.emit(Self.count(rows))
    }

    /// Returns once the list has taken the rows and the count answered last.
    func taken() async throws {
        try await Wait.until {
            list.delivered == delivered && list.positionCount == counted
        }
    }

    private static func delivery(
        _ rows: [Row],
        window: Range<Int>,
        topRowMovedBy: Int = 0
    ) -> ListViewDelivery<Row> {
        ListViewDelivery(
            start: window.lowerBound,
            rows: Array(rows[window]),
            topRowMovedBy: topRowMovedBy
        )
    }

    private static func count(_ rows: Int) -> LibraryListCount {
        LibraryListCount(
            rows: UInt64(rows),
            items: UInt64(rows),
            extra: .library(.none)
        )
    }
}

extension ChangingList where Row == BridgeAlbum {
    /// A list of albums, each titled by its id.
    static func albums(_ ids: [String]) -> ChangingList {
        ChangingList(ids) {
            makeBridgeAlbum(
                id: $0,
                title: $0,
                artistNames: "Artist",
                primaryReleaseId: "release-\($0)"
            )
        }
    }
}
