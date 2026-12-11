import AppKit

@testable import MacComponents
@testable import baeTestSupport

/// A drag of a hosted window's edge, in steps of a point or more. The window
/// comes to rest after each step, so SwiftUI runs the updates of one step
/// before the next one comes, as it does between the frames of a real drag.
/// Steps made in one turn of the run loop would reach SwiftUI as one change.
@MainActor
enum HostedResize {
    /// A recorder that counts work and records no window, for a view hosted
    /// outside the main window.
    static func counter() throws -> MotionRecorder {
        try MotionRecorder(
            folder: FileManager.default.temporaryDirectory
                .appendingPathComponent(UUID().uuidString, isDirectory: true)
        )
    }

    /// Drags the window's side edge in `steps` steps of `stride` points,
    /// narrower each time.
    static func narrow(
        _ window: NSWindow,
        steps: Int,
        stride: CGFloat
    ) async throws {
        let start = window.frame
        for step in 1...steps {
            window.setFrame(
                CGRect(
                    x: start.minX,
                    y: start.minY,
                    width: start.width - stride * CGFloat(step),
                    height: start.height
                ),
                display: true
            )
            try await rest(window)
        }
    }

    /// Drags the window's bottom edge in `steps` steps of `stride` points,
    /// shorter each time.
    static func shorten(
        _ window: NSWindow,
        steps: Int,
        stride: CGFloat
    ) async throws {
        let start = window.frame
        for step in 1...steps {
            let height = start.height - stride * CGFloat(step)
            window.setFrame(
                CGRect(
                    x: start.minX,
                    y: start.maxY - height,
                    width: start.width,
                    height: height
                ),
                display: true
            )
            try await rest(window)
        }
    }

    /// Return once `window`'s tree has come to rest.
    static func rest(_ window: NSWindow) async throws {
        guard let content = window.contentView else {
            preconditionFailure("a hosted window has its content view")
        }
        try await SnapshotTestSupport.settle(content)
    }
}
