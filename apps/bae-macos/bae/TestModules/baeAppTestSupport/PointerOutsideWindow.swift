import AppKit
import BaeKitViews

/// A window that answers where the pointer is with the point a test sets.
@MainActor
protocol PointerAnsweringWindow: NSWindow {
    var pointer: NSPoint { get set }
}

/// A test's window, which answers that the pointer is outside it, takes a new
/// size with no animation, and leaves a press on its title bar to the views.
///
/// After each update SwiftUI asks the window where the pointer is and hovers
/// the view under it, with no event that `PersonInputDrop` could stop, so the
/// pointer of the Mac that runs the tests would hover a test's views whenever
/// it rests where the virtual display lies. A test hovers a view through the
/// view's own tracking, as it sends its own clicks, and sets `pointer` to the
/// point it hovers, which the window then answers.
///
/// AppKit animates a zoom in as many steps as the Mac has time for, and the
/// views lay out again at each step, so the work a test counts would follow
/// the Mac's load.
///
/// AppKit puts click recognizers on a window's frame for single and double
/// clicks on the title bar. They take part in a press there while the window
/// is not key, as a test's window is outside its key focus scopes, and can then
/// take the press from the SwiftUI button under it, such as one in the top row
/// of a screen that a test hosts with no title bar of bae's own. So the window
/// turns the recognizers off. bae's own windows leave them on: in the key
/// window of the active app, where a person works, they take no part in a
/// press. bae's title bar handles its double click itself (`WindowDragArea`).
class PointerOutsideWindow: NSWindow, PointerAnsweringWindow {
    /// A test's window around `content`: one that can become key, or one that
    /// never does (`SnapshotTestWindow`), whose tables take each press whether
    /// or not the Mac's key focus is bae's.
    static func around(_ content: NSViewController, takesKey: Bool)
        -> PointerOutsideWindow
    {
        takesKey
            ? PointerOutsideWindow(contentViewController: content)
            : SnapshotTestWindow(contentViewController: content)
    }

    /// Where the window answers that the pointer is, in its coordinates.
    var pointer = NSPoint(x: -1, y: -1)

    override var mouseLocationOutsideOfEventStream: NSPoint { pointer }

    override func animationResizeTime(_: NSRect) -> TimeInterval { 0 }

    override func sendEvent(_ event: NSEvent) {
        // At each press, since AppKit owns the frame view and its recognizers.
        if event.type == .leftMouseDown {
            for recognizer in contentView?.superview?.gestureRecognizers ?? []
            where recognizer is NSClickGestureRecognizer {
                recognizer.isEnabled = false
            }
        }
        super.sendEvent(event)
    }

    /// Whether Tab stops at buttons, checkboxes and switches
    /// (`SnapshotTestSupport.withKeyboardNavigation`).
    let keyboardNavigation = HostedKeyboardNavigation()

    /// Answers AppKit's private `-[NSWindow _allowsAnyValidResponder]`, by
    /// which a window decides whether Tab stops at those controls, so that a
    /// test can turn the Mac's Keyboard navigation on for its window. No
    /// documented way does the job: AppKit reads the setting from the person's
    /// global preferences, past a process's own defaults, and never reads an
    /// override of `NSApplication.isFullKeyboardAccessEnabled`, which answers
    /// here while the window follows the Mac's setting.
    @objc(_allowsAnyValidResponder)
    func allowsAnyValidResponder() -> Bool {
        keyboardNavigation.setting.isOn
    }
}
