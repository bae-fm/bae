import AppKit
import BaeKit
import Combine
import SwiftUI
import os.log

private let logger = Logger.bae("WindowCrossfade")

extension CALayer {
    /// Crossfades what this layer and its sublayers show now to what the
    /// current transaction changes them to, over `duration`. The render
    /// server plays the fade, so the app lays out once, for where it ends.
    func addCrossfade(duration: CFTimeInterval) {
        let fade = CATransition()
        fade.type = .fade
        fade.duration = duration
        fade.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
        add(fade, forKey: kCATransition)
    }
}

/// Crossfades the window's content over `duration` each time `changes` sends,
/// so a change that the person makes there fades from what the window showed
/// to what it shows. Send before the change, in the same update.
public struct WindowCrossfade: NSViewRepresentable {
    private let changes: AnyPublisher<Void, Never>
    private let duration: CFTimeInterval

    @Environment(BugReports.self)
    private var bugReports

    public init(changes: AnyPublisher<Void, Never>, duration: CFTimeInterval) {
        self.changes = changes
        self.duration = duration
    }

    public func makeNSView(context _: Context) -> NSView {
        let view = CrossfadeNSView()
        view.listen(to: changes, duration: duration, bugReporter: bugReports)
        return view
    }

    public func updateNSView(_: NSView, context _: Context) {}
}

/// The view that knows its window and fades the window's content when told.
private final class CrossfadeNSView: NSView {
    private var subscription: AnyCancellable?

    override init(frame: NSRect) {
        super.init(frame: frame)
        // Out of the view tree's drawing: it only knows its window.
        isHidden = true
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    func listen(
        to changes: AnyPublisher<Void, Never>,
        duration: CFTimeInterval,
        bugReporter: any BridgeBugReporter
    ) {
        subscription = changes.sink { [weak self] in
            self?.crossfade(duration: duration, bugReporter: bugReporter)
        }
    }

    /// A switch comes from a press in this view's window, so a missing
    /// window, content view or layer is a bug: it is reported, and the window
    /// changes without the fade.
    private func crossfade(
        duration: CFTimeInterval,
        bugReporter: any BridgeBugReporter
    ) {
        let missing: String
        if let layer = window?.contentView?.layer {
            layer.addCrossfade(duration: duration)
            return
        }
        else if window == nil {
            missing = "the view is in no window"
        }
        else if window?.contentView == nil {
            missing = "the window has no content view"
        }
        else {
            missing = "the window's content view has no layer"
        }
        logger.reportBug(
            operation: "crossfade a window",
            detail: missing,
            to: bugReporter
        )
    }
}
