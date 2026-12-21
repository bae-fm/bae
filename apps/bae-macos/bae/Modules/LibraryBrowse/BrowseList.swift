import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import PageHeading
import SwiftUI

/// The composer/artist browser's master list: virtualized rows over a
/// `PaginatedList`; each row on screen keeps the list loading that row until
/// the row leaves the screen.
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
    /// Where the list scrolls: at the kept offset when it first draws.
    @State
    private var position: ScrollPosition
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
        _position = State(initialValue: ScrollPosition(y: kept?.offset ?? 0))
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
                ForEach(0..<list.positionCount, id: \.self) { index in
                    row(index)
                        .readTaskOnAppearance(
                            id: RowLoadID(epoch: list.loadEpoch, index: index)
                        ) {
                            await list.holdPage(containing: index)
                        }
                        .measuresRow(into: fit, of: list)
                }
            }
            .collapsesLibraryHeading(keeping: kept)
        }
        .scrollPosition(Binding(get: { position }, set: { position = $0 }))
        // The list sizes its window from the rows the screen fits.
        .measuresScreen(into: fit, of: list)
        .countsLayout(countsBody)
    }
}
