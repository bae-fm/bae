import AppKit

@testable import ShotsHarness

/// The virtual display that `builds-next` leases to the run and names in
/// BUILDS_DISPLAY, which each window of a Mac test shows on. The run adds and
/// removes no display.
///
/// A test places each window here before it orders the window in, and a
/// window with no place here throws in place of showing on a display of the
/// person at the Mac. AppKit puts a sheet and an alert over their window, and
/// bae puts its layers, menus and popovers there, so they show on the display
/// with it.
@MainActor
enum LeasedDisplay {
    /// Where a window goes on the display.
    enum Place {
        /// In the middle, where a sheet, an alert or a popover larger than
        /// its window has room on each side of it.
        case centre
        /// At the top left of the area below the menu bar.
        case topLeft
        /// With its bottom left corner at the point that the closure gives
        /// for the area below the menu bar.
        case at((NSRect) -> NSPoint)
    }

    /// The display's area below the menu bar, in screen coordinates.
    static func area() throws -> NSRect {
        try screen().visibleFrame
    }

    /// Moves `window`, which keeps its size, to `place`. Throws when builds
    /// leased no display to the run, and when the display does not hold the
    /// whole window there.
    static func put(_ window: NSWindow, at place: Place = .centre) throws {
        let screen = try screen()
        let area = screen.visibleFrame
        let size = window.frame.size
        let origin =
            switch place {
            case .centre:
                NSPoint(
                    x: (screen.frame.midX - size.width / 2).rounded(),
                    y: (screen.frame.midY - size.height / 2).rounded()
                )
            case .topLeft:
                NSPoint(x: area.minX, y: area.maxY - size.height)
            case .at(let point): point(area)
            }
        let frame = NSRect(origin: origin, size: size)
        guard screen.frame.contains(frame) else {
            throw WindowOffDisplay(frame: frame, display: screen.frame)
        }
        window.setFrameOrigin(origin)
    }

    private static func screen() throws -> NSScreen {
        try ShotDisplay.leased().screen()
    }

    /// A window that the leased display does not hold whole.
    struct WindowOffDisplay: Error, CustomStringConvertible {
        let frame: NSRect
        let display: NSRect

        var description: String {
            "the window's frame \(frame) is not wholly on the display that builds leased to the run, \(display)"
        }
    }
}
