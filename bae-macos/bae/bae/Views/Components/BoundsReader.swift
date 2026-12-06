import AppKit
import SwiftUI

/// Reports the size of the view it is the background of, from that view's own
/// layout in AppKit, at each size the window gives it. The report is not a
/// SwiftUI update: it changes no state, so a resize runs no view's body again.
struct BoundsReader: NSViewRepresentable {
    let onChange: @MainActor (CGSize) -> Void

    func makeNSView(context: Context) -> BoundsReaderView {
        let view = BoundsReaderView()
        view.onChange = onChange
        return view
    }

    func updateNSView(_ view: BoundsReaderView, context: Context) {
        view.onChange = onChange
    }
}

final class BoundsReaderView: NSView {
    var onChange: (@MainActor (CGSize) -> Void)?
    private var reported: CGSize?

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        report()
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        report()
    }

    private func report() {
        guard window != nil, reported != bounds.size else { return }
        reported = bounds.size
        MainActor.assumeIsolated { onChange?(bounds.size) }
    }
}

/// The latest size a `BoundsReader` reported, which a task waits for when it
/// first needs one. Nothing observes it.
@MainActor
final class ReportedSize {
    private(set) var size: CGSize?
    private var waiting: [CheckedContinuation<CGSize, Never>] = []

    func report(_ size: CGSize) {
        self.size = size
        let ready = waiting
        waiting = []
        for continuation in ready { continuation.resume(returning: size) }
    }

    /// The size now, or the first one reported.
    func read() async -> CGSize {
        if let size { return size }
        return await withCheckedContinuation { waiting.append($0) }
    }
}
