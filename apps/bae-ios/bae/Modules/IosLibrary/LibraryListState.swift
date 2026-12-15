import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A list's screen by what its reads answered: nothing until the first read
/// answers, a notice with Details and Retry when it failed, `empty` when the
/// list holds no rows, else the rows (`rows`), whose window fits the screen
/// from the height of the rows it draws.
public struct LibraryListState<
    Row: Identifiable & Sendable & Equatable,
    Rows: View
>: View where Row.ID: Sendable {
    @CountsBody(LibraryListState.self)
    private var countsBody

    private let list: PaginatedList<Row>
    private let failed: Text
    private let empty: Text
    private let rows: Rows

    @Environment(SessionMessages.self)
    private var messages
    /// The first load Retry started.
    @State
    private var retryLoad = CancellableTaskSlot()

    public init(
        _ list: PaginatedList<Row>,
        failed: Text,
        empty: Text,
        @ViewBuilder rows: () -> Rows
    ) {
        self.list = list
        self.failed = failed
        self.empty = empty
        self.rows = rows()
    }

    public var body: some View {
        // A stack, not a Group, so the notice leaving as Retry's load starts
        // doesn't cancel the load.
        ZStack { content }
            .onDisappear { retryLoad.cancel() }
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var content: some View {
        if let error = list.initialLoadError {
            IosNotice(
                failed,
                tone: .danger,
                look: .centered,
                primary: IosNoticeButton(label: Text("Retry")) {
                    retryLoad.replace { [list] in await list.loadInitial() }
                },
                secondary: IosNoticeButton(label: Text("Details")) {
                    messages.show(error)
                }
            )
            .padding(.horizontal, ThemeSpace.edge)
            .iosFillsScreen()
        }
        else if let count = list.count {
            if count.rows == 0 {
                IosContentUnavailable(empty).iosFillsScreen()
            }
            else {
                rows
            }
        }
    }
}

extension View {
    /// Size `list`'s window to the screen's height, from the shortest row
    /// this view draws `columns` to a line.
    public func fitsWindow<Row: Identifiable & Sendable & Equatable>(
        of list: PaginatedList<Row>,
        rowHeight: CGFloat?,
        columns: Int = 1
    ) -> some View where Row.ID: Sendable {
        modifier(FitsWindow(list: list, rowHeight: rowHeight, columns: columns))
    }

    /// Report this row's height into `rowHeight`, which keeps the shortest.
    public func measuresRow(into rowHeight: Binding<CGFloat?>) -> some View {
        onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            guard $0 > 0 else { return }
            rowHeight.wrappedValue = min(rowHeight.wrappedValue ?? $0, $0)
        }
    }
}

private struct FitsWindow<Row: Identifiable & Sendable & Equatable>: ViewModifier
where Row.ID: Sendable {
    let list: PaginatedList<Row>
    let rowHeight: CGFloat?
    let columns: Int

    @Environment(\.iosScreenRemainingHeight)
    private var height

    func body(content: Content) -> some View {
        content.onChange(of: [height, rowHeight ?? 0], initial: true) { _, measured in
            list.fit(height: measured[0], rowHeight: measured[1], columns: columns)
        }
    }
}
