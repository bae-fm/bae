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
    Item: Hashable & Sendable,
    RowContent: View
>: View
where Row.ID: Sendable {
    @CountsBody(KeptListRows.self)
    private var countsBody

    private let list: PaginatedList<Row>
    private let positions: @MainActor () -> Range<Int>
    private let items: @MainActor () -> (Int) -> Item?
    private let row: (Int) -> RowContent

    /// The rows at `positions` of the list. `items` gives what names the row
    /// at each position, as the list is when the view reads it.
    public init(
        list: PaginatedList<Row>,
        positions: @autoclosure @escaping @MainActor () -> Range<Int>,
        items: @escaping @MainActor () -> (Int) -> Item?,
        @ViewBuilder row: @escaping (Int) -> RowContent
    ) {
        self.list = list
        self.positions = positions
        self.items = items
        self.row = row
    }

    /// The rows from the list's first, each named by its id.
    public init(
        list: PaginatedList<Row>,
        limit: (@MainActor () -> Int)? = nil,
        @ViewBuilder row: @escaping (Int) -> RowContent
    ) where Item == Row.ID {
        self.init(
            list: list,
            positions: 0..<(limit?() ?? list.stackPositionCount),
            items: {
                let delivered = list.delivered
                return { delivered?.row(at: $0)?.id }
            },
            row: row
        )
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        // Read here, so that each delivery gives the rows their ids again.
        let places = ListPlaces(
            in: list.loadEpoch,
            positions: positions(),
            read: list.delivered?.positions,
            item: items()
        )
        ForEach(places) { place in
            row(place.load.index)
                .keptRow(place, in: places)
                .readTaskOnAppearance(id: place.load) {
                    await list.holdPage(containing: place.load.index)
                }
        }
    }
}
