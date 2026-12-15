import AppKit
import SwiftUI

/// Tells of each new size of the view it is the background of, from that
/// view's own layout in AppKit. The call is not a SwiftUI update: it changes
/// no state, so a resize runs no view's body again.
struct BoundsReader: NSViewRepresentable {
    let onResize: @MainActor () -> Void

    func makeNSView(context: Context) -> BoundsReaderView {
        let view = BoundsReaderView()
        view.onResize = onResize
        return view
    }

    func updateNSView(_ view: BoundsReaderView, context: Context) {
        view.onResize = onResize
    }
}

final class BoundsReaderView: NSView {
    var onResize: (@MainActor () -> Void)?

    override func setFrameSize(_ newSize: NSSize) {
        let changed = newSize != frame.size
        super.setFrameSize(newSize)
        if changed { MainActor.assumeIsolated { onResize?() } }
    }
}
