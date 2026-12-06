import AppKit

@testable import bae

/// A live resize of a hosted window, which the tests of fast values count the
/// SwiftUI work of: the window server gives one size at a time, and each is
/// laid out and drawn, and the updates it asks for run, before the next.
@MainActor
enum ResizeSteps {
    /// The steps of one drag.
    static let count = 30

    /// A recorder for the views of a hosted window to count their work on,
    /// which records no window.
    static func recorder() throws -> MotionRecorder {
        try MotionRecorder(
            folder: FileManager.default.temporaryDirectory
                .appendingPathComponent(UUID().uuidString, isDirectory: true)
        )
    }

    /// Drags the window's bottom right corner in and up, `count` steps of ten
    /// points across and four points down.
    static func shrink(_ window: NSWindow) async throws {
        let start = window.frame
        for step in 1...count {
            window.setFrame(
                CGRect(
                    x: start.minX,
                    y: start.minY + CGFloat(4 * step),
                    width: start.width - CGFloat(10 * step),
                    height: start.height - CGFloat(4 * step)
                ),
                display: true
            )
            window.contentView?.layoutSubtreeIfNeeded()
            // SwiftUI runs the updates a step asks for on a later turn of
            // the run loop: steps run in one turn would reach it as one.
            try await Wait.nextIdle(
                before: ContinuousClock.now.advanced(by: .seconds(5)),
                file: #filePath,
                line: #line
            )
        }
    }
}

/// A count that a test's view builder or body bumps, read after the drag.
@MainActor
final class WorkCount {
    private(set) var value = 0

    /// Counts one run of the builder or body that returns `view`.
    func counting<Counted>(_ view: Counted) -> Counted {
        value += 1
        return view
    }
}

/// The size a view took, which a test's view reports from its own geometry
/// without a SwiftUI update.
@MainActor
final class SizeSink {
    var size: CGSize = .zero
}
