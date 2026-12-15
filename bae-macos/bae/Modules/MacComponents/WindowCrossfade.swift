import AppKit
import Combine
import SwiftUI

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

    public init(changes: AnyPublisher<Void, Never>, duration: CFTimeInterval) {
        self.changes = changes
        self.duration = duration
    }

    public func makeNSView(context _: Context) -> NSView {
        let view = CrossfadeNSView()
        view.listen(to: changes, duration: duration)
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
        duration: CFTimeInterval
    ) {
        subscription = changes.sink { [weak self] in
            self?.window?.contentView?.layer?
                .addCrossfade(duration: duration)
        }
    }
}
