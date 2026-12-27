import AppKit
import MacComponents
import SwiftUI

/// The line that shows the gap a drop over the queue's table would fill.
@MainActor
final class QueueInsertLine {
    private let view: QueueRowHostingView = {
        let view = QueueRowHostingView(
            rootView: AnyView(MacQueueInsertLine())
        )
        view.sizingOptions = []
        view.safeAreaRegions = []
        view.isHidden = true
        view.wantsLayer = true
        view.layer?.zPosition = QueueDepth.insertLine
        return view
    }()

    /// Draws the line at `y` across `table`.
    func show(at y: CGFloat, in table: NSView) {
        if view.superview == nil { table.addSubview(view) }
        view.frame = NSRect(
            x: 0,
            y: y - 1,
            width: table.bounds.width,
            height: 2
        )
        view.isHidden = false
    }

    func hide() {
        view.isHidden = true
    }
}
