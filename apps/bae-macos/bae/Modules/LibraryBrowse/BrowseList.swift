import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import PageHeading
import SwiftUI

/// The composer/artist browser's master list: virtualized rows over a
/// `PaginatedList`; each row on screen keeps the list loading that row until
/// the row leaves the screen. When rows come or go above the rows on screen,
/// the top row stays where it is.
///
/// Two lists are equal when they list the same `PaginatedList` and keep the
/// same scroll. The row closure stays out of the comparison, as a closure has
/// none. A row closure reads observable state, which runs the list's body
/// when it changes, and passes its row view a binding or an observable
/// object, which the row view reads in its own body: a caller whose body runs
/// again for a pick then runs no body of the list, and a row's inputs stay
/// the same.
public struct BrowseList<
    Row: Identifiable & Sendable & Equatable,
    RowView: View
>: View, @MainActor Equatable
where Row.ID: Sendable {
    @CountsBody(BrowseList.self)
    private var countsBody

    let list: PaginatedList<Row>
    let row: (Int) -> RowView
    /// The scroll the list keeps while it is out of view, or nil for a list
    /// that starts at its top each time.
    let kept: KeptScroll?
    /// The list's height and its shortest row's, which size its window.
    @State
    private var fit = ListScreenFit()

    public init(
        list: PaginatedList<Row>,
        kept: KeptScroll? = nil,
        row: @escaping (Int) -> RowView
    ) {
        self.list = list
        self.kept = kept
        self.row = row
    }

    public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.list === rhs.list && lhs.kept === rhs.kept
    }

    public var body: some View {
        // A scroll view of a lazy stack, not a `List`: a macOS `List` insets
        // each row by about 8 points at the sides and 4 above and below, and
        // draws dividers, none of which the boards draw.
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 0) {
                BrowseRows(list: list, fit: fit, row: row)
            }
            .collapsesLibraryHeading(keeping: kept)
        }
        .keepsTopRow(from: kept?.offset, staysAtTop: false) {
            list.contentRevision
        }
        // The list sizes its window from the rows the screen fits.
        .measuresScreen(into: fit, of: list)
        .countsLayout(countsBody)
    }
}

/// The list's rows, each identified by the item at its position, so that the
/// list can keep an item in place as others come and go above it. Only this
/// view reads the list's delivery for those ids.
private struct BrowseRows<
    Row: Identifiable & Sendable & Equatable,
    RowContent: View
>: View
where Row.ID: Sendable {
    @CountsBody(BrowseRows.self)
    private var countsBody

    let list: PaginatedList<Row>
    let fit: ListScreenFit
    let row: (Int) -> RowContent

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        // Read here, so that each delivery gives the rows their ids again.
        let delivered = list.delivered
        let places = ListPlace.places(
            in: list.loadEpoch,
            count: list.stackPositionCount
        ) {
            delivered?.row(at: $0)?.id
        }
        ForEach(places) { place in
            row(place.load.index)
                .keptRow(id: place.id)
                .readTaskOnAppearance(id: place.load) {
                    await list.holdPage(containing: place.load.index)
                }
                .measuresRow(into: fit, of: list)
        }
    }
}
