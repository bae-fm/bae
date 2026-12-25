import AppKit

/// A test's window, which answers that the pointer is outside it. After each
/// update SwiftUI asks the window where the pointer is and hovers the view
/// under it, with no event that `PersonInputDrop` could stop, so the pointer
/// of the Mac that runs the tests would hover a test's views whenever it
/// rests where the virtual display lies. A test hovers a view through the
/// view's own tracking, as it sends its own clicks, and sets `pointer` to the
/// point it hovers, which the window then answers.
class PointerOutsideWindow: NSWindow {
    /// Where the window answers that the pointer is, in its coordinates.
    var pointer = NSPoint(x: -1, y: -1)

    override var mouseLocationOutsideOfEventStream: NSPoint { pointer }
}
