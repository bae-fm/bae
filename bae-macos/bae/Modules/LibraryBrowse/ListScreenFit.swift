import BaeKit
import BaeKitServices
import SwiftUI

/// What a list on screen measures to size its window: its height, and the
/// height of the shortest row it has drawn, placeholders included. Each
/// measurement sizes the list's window at once, so no view holds the
/// measures in state: a resize step reaches the list, not the view that
/// holds this.
@MainActor
public final class ListScreenFit {
    public init() {}

    private var height: CGFloat = 0
    private var rowHeight: CGFloat?

    /// The screen is `measured` tall: size `list`'s window to it.
    func screen<Row: Identifiable & Sendable & Equatable>(
        _ measured: CGFloat,
        of list: PaginatedList<Row>
    ) where Row.ID: Sendable {
        guard measured != height else { return }
        height = measured
        sizeWindow(of: list)
    }

    /// The list drew a row `drawn` tall; the fit keeps the shortest.
    func row<Row: Identifiable & Sendable & Equatable>(
        _ drawn: CGFloat,
        of list: PaginatedList<Row>
    ) where Row.ID: Sendable {
        guard drawn > 0, drawn < (rowHeight ?? .infinity) else { return }
        rowHeight = drawn
        sizeWindow(of: list)
    }

    private func sizeWindow<Row: Identifiable & Sendable & Equatable>(
        of list: PaginatedList<Row>
    ) where Row.ID: Sendable {
        guard let rowHeight else { return }
        list.fit(height: height, rowHeight: rowHeight)
    }
}

extension View {
    /// Measure this list's height on screen, and size `list`'s window to the
    /// rows `fit` says the screen fits.
    public func measuresScreen<Row: Identifiable & Sendable & Equatable>(
        into fit: ListScreenFit,
        of list: PaginatedList<Row>
    ) -> some View where Row.ID: Sendable {
        onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            fit.screen($0, of: list)
        }
    }

    /// Measure this row's height into `fit`, which keeps the shortest and
    /// sizes `list`'s window to it.
    public func measuresRow<Row: Identifiable & Sendable & Equatable>(
        into fit: ListScreenFit,
        of list: PaginatedList<Row>
    ) -> some View where Row.ID: Sendable {
        onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            fit.row($0, of: list)
        }
    }
}
