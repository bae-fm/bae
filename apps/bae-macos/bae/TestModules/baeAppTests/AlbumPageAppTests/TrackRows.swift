import AppKit
import Testing

@testable import baeAppHost

/// The track rows that an album's page has built, each in a hosting view of
/// its own.
@MainActor
enum TrackRows {
    /// The views that host the rows the page in `window` has built.
    static func built(in window: NSWindow) throws -> [NSView] {
        let content = try #require(window.contentView)
        return views(under: content)
            .filter { typeName($0).hasPrefix("TrackRowsView<") }
            .flatMap(\.subviews)
    }

    /// `view` and every view inside it.
    static func views(under view: NSView) -> [NSView] {
        [view] + view.subviews.flatMap(views)
    }

    static func typeName(_ view: NSView) -> String {
        String(describing: type(of: view))
    }
}

/// A built row and the point in its window at which a test points at it.
struct PointedRow {
    let view: NSView
    let point: NSPoint
}

extension HarnessWindow {
    /// The built row of the track titled `title`, pointed at its title.
    func trackRow(_ title: String) throws -> PointedRow {
        try trackRow(titledAt: textFrame(title))
    }

    /// The built row whose title has the frame `title`, pointed at it.
    func trackRow(titledAt title: CGRect) throws -> PointedRow {
        let point = inWindow(title.center)
        let view = try #require(
            try TrackRows.built(in: window)
                .first { $0.convert($0.bounds, to: nil).contains(point) },
            "the page has built no row at \(title)"
        )
        return PointedRow(view: view, point: point)
    }

    /// The button named `name` inside the row `row`, when the row shows one.
    func button(named name: String, in row: PointedRow) throws -> CGRect? {
        let box = row.view.convert(row.view.bounds, to: nil)
        return try elements(of: .button)
            .first {
                names($0).contains(name)
                    && box.contains(inWindow(frame(of: $0).center))
            }
            .map { frame(of: $0) }
    }
}
