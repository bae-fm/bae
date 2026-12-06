import AppKit

@testable import bae

/// A drag of a hosted window's edge, as the window server gives it: steps of
/// a point or more, each laid out and drawn at once.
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
    static func narrow(_ window: NSWindow, steps: Int, stride: CGFloat) {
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
        }
    }

    /// Drags the window's bottom edge in `steps` steps of `stride` points,
    /// shorter each time.
    static func shorten(_ window: NSWindow, steps: Int, stride: CGFloat) {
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
        }
    }
}
