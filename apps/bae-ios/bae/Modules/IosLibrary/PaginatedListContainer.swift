import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// Opens the list `open` makes while the view shows, opens it again on each
/// new `key`, such as a new sort or a new search, and cancels it when the
/// view goes; draws the list with `content` once it is open. The first list
/// draws as it opens. A later one replaces the list drawn only once its rows,
/// count and artist headings answer, or a read fails, so the screen keeps the
/// last rows and headings while the new ones load.
public struct PaginatedListContainer<
    Row: Identifiable & Sendable & Equatable,
    Key: Hashable,
    Content: View
>: View where Row.ID: Sendable {
    @CountsBody(PaginatedListContainer.self)
    private var countsBody

    private let key: Key
    private let open: () -> PaginatedList<Row>
    private let content: (PaginatedList<Row>) -> Content

    /// The list drawn.
    @State
    private var list: PaginatedList<Row>?

    public init(
        key: Key,
        open: @escaping () -> PaginatedList<Row>,
        @ViewBuilder content: @escaping (PaginatedList<Row>) -> Content
    ) {
        self.key = key
        self.open = open
        self.content = content
    }

    public var body: some View {
        // A view that is always there carries the task: SwiftUI runs no task
        // on a view that draws nothing, as an empty Group does before the
        // list opens.
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            if let list {
                content(list)
            }
        }
        .readTaskOnAppearance(id: key) {
            let opened = open()
            opened.replace(list)
            if list == nil { list = opened }
            await opened.loadInitial()
            await opened.waitForAnswers()
            if !Task.isCancelled, list !== opened {
                list?.cancel()
                list = opened
            }
            await Task.untilCancelled()
            // A list a newer key replaced before it answered never drew; the
            // list drawn stays until the newer one replaces it, or the view
            // goes.
            if list !== opened { opened.cancel() }
        }
        .onDisappear {
            list?.cancel()
            list = nil
        }
        .countsLayout(countsBody)
    }
}
