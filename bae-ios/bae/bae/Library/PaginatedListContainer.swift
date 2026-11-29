import BaeKit
import SwiftUI

/// Opens the list `open` makes while the view shows, opens it again on each
/// new `key`, such as a new sort, and cancels it when the view goes; draws
/// the list with `content` once it is open.
struct PaginatedListContainer<
    Row: Identifiable & Sendable & Equatable,
    Key: Hashable,
    Content: View
>: View where Row.ID: Sendable {
    private let key: Key
    private let open: () -> PaginatedList<Row>
    private let content: (PaginatedList<Row>) -> Content

    @State
    private var list: PaginatedList<Row>?

    init(
        key: Key,
        open: @escaping () -> PaginatedList<Row>,
        @ViewBuilder content: @escaping (PaginatedList<Row>) -> Content
    ) {
        self.key = key
        self.open = open
        self.content = content
    }

    var body: some View {
        // A view that is always there carries the task: SwiftUI runs no task
        // on a view that draws nothing, as an empty Group does before the
        // list opens.
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            if let list {
                content(list)
            }
        }
        .task(id: key) {
            let opened = open()
            list = opened
            await opened.loadInitial()
            await Task.untilCancelled()
            opened.cancel()
        }
    }
}
