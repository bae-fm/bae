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
        // A view that has no size yet has nothing to report.
        guard window != nil, bounds.width > 0, bounds.height > 0,
            reported != bounds.size
        else { return }
        reported = bounds.size
        MainActor.assumeIsolated { onChange?(bounds.size) }
    }
}

/// The latest size a `BoundsReader` reported, which a task waits for when it
/// first needs one. Nothing observes it.
@MainActor
final class ReportedSize {
    private(set) var size: CGSize?
    private var waiting: [UUID: CheckedContinuation<CGSize?, Never>] = [:]

    func report(_ size: CGSize) {
        self.size = size
        let ready = waiting
        waiting = [:]
        for continuation in ready.values {
            continuation.resume(returning: size)
        }
    }

    /// The size now, or the first one reported; nil when the task that waits
    /// is cancelled first.
    func read() async -> CGSize? {
        if let size { return size }
        let id = UUID()
        return await withTaskCancellationHandler {
            await withCheckedContinuation { waiting[id] = $0 }
        } onCancel: {
            Task { @MainActor in self.cancelRead(id) }
        }
    }

    private func cancelRead(_ id: UUID) {
        waiting.removeValue(forKey: id)?.resume(returning: nil)
    }
}
