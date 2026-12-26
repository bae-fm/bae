import AppKit
import BaeKit
import MacComponents
import OSLog

extension NSView {
    /// Whether the screen shows `layer`, of this view's window, at `point`,
    /// in the window's coordinates.
    func shows(
        _ layer: CALayer?,
        at point: NSPoint,
        reportingTo bugReporter: BugReports?
    ) -> Bool {
        // A view with no layer yet, a view in no window, a layer not
        // displayed yet and a layer faded out are not on screen.
        guard let layer, let window, let shown = layer.presentation(),
            shown.opacity > 0
        else { return false }
        do {
            return try window.drawnFrame(of: layer)?.contains(point) == true
        }
        catch {
            albumGridMotionLogger.reportBug(
                operation: "find what the album grid draws under a press",
                detail: AppBug(
                    "the frame the grid draws a layer in could not be read",
                    error: error
                ),
                to: bugReporter
            )
            return false
        }
    }
}

extension AlbumGridDocumentView {
    /// Whether the screen shows `layer` at `point`, in the window's
    /// coordinates.
    func draws(_ layer: CALayer?, at point: NSPoint) -> Bool {
        shows(layer, at: point, reportingTo: bugReporter)
    }

    /// The SwiftUI views the grid shows over and among its cards: the pinned
    /// strip, the artists' headings and the albums' details, a closing one
    /// too.
    var hostedViews: [NSView] {
        let strip = [pinned.view].compactMap(\.self).filter { !$0.isHidden }
        return strip + slots.values.compactMap(\.hosted)
    }
}
