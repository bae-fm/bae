import BaeKitServices
import SwiftUI

/// The rows of a `PaginatedList` in a stack that keeps its top row
/// (`keepsTopRow`, `keepsTopRowOfLists`): a row for each position the stack
/// lays out, identified by the item there, so that the scroll view can keep
/// that item in place as others come and go above it. A stack cut at `limit`
/// rows lays out that many from the start, before the list has counted its
/// rows. Only this view reads the list's delivery for those ids, and calls
/// `limit`, so that a limit that changes with a delivery draws these rows
/// alone again.
public struct KeptListRows<
    Row: Identifiable & Sendable & Equatable,
    RowContent: View
>: View
where Row.ID: Sendable {
    @CountsBody(KeptListRows.self)
    private var countsBody

    private let list: PaginatedList<Row>
    private let limit: (@MainActor () -> Int)?
    private let row: (Int) -> RowContent

    public init(
        list: PaginatedList<Row>,
        limit: (@MainActor () -> Int)? = nil,
        @ViewBuilder row: @escaping (Int) -> RowContent
    ) {
        self.list = list
        self.limit = limit
        self.row = row
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        // Read here, so that each delivery gives the rows their ids again.
        let delivered = list.delivered
        let places = ListPlace.places(
            in: list.loadEpoch,
            count: limit?() ?? list.stackPositionCount
        ) {
            delivered?.row(at: $0)?.id
        }
        ForEach(places) { place in
            row(place.load.index)
                .keptRow(id: place.id)
                .readTaskOnAppearance(id: place.load) {
                    await list.holdPage(containing: place.load.index)
                }
        }
    }
}
