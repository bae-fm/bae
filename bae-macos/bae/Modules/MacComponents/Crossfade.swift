import AppKit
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

/// Crossfades the window's content over `duration` in the update in which
/// `changes` takes a new number, so a change that the person makes there fades
/// from what the window showed to what it shows.
public struct WindowCrossfade: NSViewRepresentable {
    private let changes: Int
    private let duration: CFTimeInterval

    public init(changes: Int, duration: CFTimeInterval) {
        self.changes = changes
        self.duration = duration
    }

    public func makeCoordinator() -> Coordinator { Coordinator(changes) }

    public func makeNSView(context _: Context) -> NSView {
        let view = NSView()
        // Out of the view tree's drawing: it only knows its window.
        view.isHidden = true
        return view
    }

    public func updateNSView(_ view: NSView, context: Context) {
        guard changes != context.coordinator.changes else { return }
        context.coordinator.changes = changes
        view.window!.contentView!.layer!.addCrossfade(duration: duration)
    }

    public final class Coordinator {
        fileprivate var changes: Int

        fileprivate init(_ changes: Int) {
            self.changes = changes
        }
    }
}
