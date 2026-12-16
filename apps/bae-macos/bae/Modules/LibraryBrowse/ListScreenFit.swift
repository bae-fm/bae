import BaeKit
import BaeKitServices
import SwiftUI

/// What a list on screen measures to size its window: its height, and the
/// height of the shortest row it has drawn, placeholders included. The
/// geometry callbacks size the window without invalidating the list's view.
@MainActor
public final class ListScreenFit {
    public init() {}

    private var height: CGFloat = 0
    private var rowHeight: CGFloat?

    fileprivate func screen(
        _ measured: CGFloat,
        sizeWindow: (CGFloat, CGFloat) -> Void
    ) {
        guard measured != height else { return }
        height = measured
        if let rowHeight { sizeWindow(height, rowHeight) }
    }

    fileprivate func row(
        _ drawn: CGFloat,
        sizeWindow: (CGFloat, CGFloat) -> Void
    ) {
        guard drawn > 0, drawn < (rowHeight ?? .infinity) else { return }
        rowHeight = drawn
        sizeWindow(height, drawn)
    }
}

extension View {
    /// Measure this list's height on screen, and size its window to the rows
    /// `fit` says the screen fits.
    public func measuresScreen(
        into fit: ListScreenFit,
        sizeWindow: @escaping (CGFloat, CGFloat) -> Void
    ) -> some View {
        onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            fit.screen($0, sizeWindow: sizeWindow)
        }
    }

    public func measuresScreen<Row: Identifiable & Sendable & Equatable>(
        into fit: ListScreenFit,
        of list: PaginatedList<Row>
    ) -> some View where Row.ID: Sendable {
        measuresScreen(into: fit) { list.fit(height: $0, rowHeight: $1) }
    }

    /// Measure this row's height, and size the window to the shortest row
    /// `fit` has seen.
    public func measuresRow(
        into fit: ListScreenFit,
        sizeWindow: @escaping (CGFloat, CGFloat) -> Void
    ) -> some View {
        onGeometryChange(for: CGFloat.self) {
            $0.size.height
        } action: {
            fit.row($0, sizeWindow: sizeWindow)
        }
    }

    public func measuresRow<Row: Identifiable & Sendable & Equatable>(
        into fit: ListScreenFit,
        of list: PaginatedList<Row>
    ) -> some View where Row.ID: Sendable {
        measuresRow(into: fit) { list.fit(height: $0, rowHeight: $1) }
    }
}
