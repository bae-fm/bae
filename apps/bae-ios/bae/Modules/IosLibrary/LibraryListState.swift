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
public struct LibraryListState<Rows: View>: View {
    @CountsBody(LibraryListState.self)
    private var countsBody

    private let initialLoadError: () -> DisplayError?
    private let count: () -> LibraryListCount?
    private let retry: @MainActor () async -> Void
    private let failed: Text
    private let emptyMessage: (LibraryListCount) -> Text
    private let rows: Rows

    @Environment(SessionMessages.self)
    private var messages
    /// The first load Retry started.
    @State
    private var retryLoad = CancellableTaskSlot()

    public init<Row: Identifiable & Sendable & Equatable>(
        _ list: PaginatedList<Row>,
        failed: Text,
        empty: Text,
        @ViewBuilder rows: () -> Rows
    ) where Row.ID: Sendable {
        self.init(
            initialLoadError: { list.initialLoadError },
            count: { list.count },
            retry: { await list.loadInitial() },
            failed: failed,
            emptyMessage: { _ in empty },
            rows: rows
        )
    }

    public init(
        initialLoadError: @escaping () -> DisplayError?,
        count: @escaping () -> LibraryListCount?,
        retry: @escaping @MainActor () async -> Void,
        failed: Text,
        emptyMessage: @escaping (LibraryListCount) -> Text,
        @ViewBuilder rows: () -> Rows
    ) {
        self.initialLoadError = initialLoadError
        self.count = count
        self.retry = retry
        self.failed = failed
        self.emptyMessage = emptyMessage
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
        if let error = initialLoadError() {
            IosNotice(
                failed,
                tone: .danger,
                look: .centered,
                primary: IosNoticeButton(label: Text("Retry")) {
                    retryLoad.replace(retry)
                },
                secondary: IosNoticeButton(label: Text("Details")) {
                    messages.show(error)
                }
            )
            .padding(.horizontal, ThemeSpace.edge)
            .iosFillsScreen()
        }
        else if let count = count() {
            if count.rows == 0 {
                IosContentUnavailable(emptyMessage(count)).iosFillsScreen()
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
        rows: MeasuredRows,
        columns: Int = 1
    ) -> some View where Row.ID: Sendable {
        modifier(
            FitsMeasuredWindow(rows: rows) { height, rowHeight in
                list.fit(height: height, rowHeight: rowHeight, columns: columns)
            }
        )
    }

    public func fitsWindow(
        rowHeight: CGFloat?,
        sizeWindow: @escaping (CGFloat, CGFloat) -> Void
    ) -> some View {
        modifier(FitsWindow(rowHeight: rowHeight, sizeWindow: sizeWindow))
    }

    /// Report this row's height into `rows`, which keeps the shortest.
    public func measuresRow(into rows: MeasuredRows) -> some View {
        onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            rows.measured($0)
        }
    }
}

/// The shortest row a list has drawn. A view keeps it in a `@State` and
/// passes it to `measuresRow` and `fitsWindow`: only the window's fit reads
/// it, so a measure runs no body of the view that holds it.
@MainActor
@Observable
public final class MeasuredRows {
    /// The shortest height reported, nil until a row reports one.
    public private(set) var shortest: CGFloat?

    public init() {}

    fileprivate func measured(_ height: CGFloat) {
        guard height > 0 else { return }
        shortest = min(shortest ?? height, height)
    }
}

private struct FitsMeasuredWindow: ViewModifier {
    let rows: MeasuredRows
    let sizeWindow: (CGFloat, CGFloat) -> Void

    @Environment(\.iosScreenRemainingHeight)
    private var height

    func body(content: Content) -> some View {
        content.onChange(of: [height, rows.shortest ?? 0], initial: true) { _, measured in
            sizeWindow(measured[0], measured[1])
        }
    }
}

private struct FitsWindow: ViewModifier {
    let rowHeight: CGFloat?
    let sizeWindow: (CGFloat, CGFloat) -> Void

    @Environment(\.iosScreenRemainingHeight)
    private var height

    func body(content: Content) -> some View {
        content.onChange(of: [height, rowHeight ?? 0], initial: true) { _, measured in
            sizeWindow(measured[0], measured[1])
        }
    }
}
