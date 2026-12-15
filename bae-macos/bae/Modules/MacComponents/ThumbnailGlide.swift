import AppKit
import SwiftUI

/// Makes the next scroll of a scroll view glide: the scroll itself lands at
/// once, and the clip view's layer plays the way there as an additive
/// animation, so the app lays out nothing for each frame.
@MainActor
final class ThumbnailGlide {
    private static let glideKey = "glide"
    private static let duration: CFTimeInterval = 0.2

    private var clip: NSClipView?
    private var origin = CGPoint.zero
    private var requested = false
    private var observers: [NSObjectProtocol] = []

    /// Glides the next scroll that lands in the scroll view, until the person
    /// scrolls it or `cancel()` says the next scroll is another one.
    func request() {
        requested = true
    }

    /// The next scroll is a put-back or the person's, so it glides no more.
    func cancel() {
        requested = false
    }

    fileprivate func attach(to clip: NSClipView?) {
        guard clip !== self.clip else { return }
        observers.forEach(NotificationCenter.default.removeObserver)
        observers = []
        self.clip = clip
        guard let clip else { return }
        origin = clip.bounds.origin
        clip.postsBoundsChangedNotifications = true
        observers.append(
            NotificationCenter.default.addObserver(
                forName: NSView.boundsDidChangeNotification,
                object: clip,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated { self?.scrolled() }
            }
        )
        // The person's own scroll is no glide.
        observers.append(
            NotificationCenter.default.addObserver(
                forName: NSScrollView.willStartLiveScrollNotification,
                object: clip.enclosingScrollView,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated { self?.cancel() }
            }
        )
    }

    private func scrolled() {
        guard let clip else { return }
        let before = origin
        origin = clip.bounds.origin
        guard requested, before != origin else { return }
        requested = false
        let glide = CABasicAnimation(keyPath: "bounds.origin")
        glide.fromValue = NSValue(
            point: CGPoint(x: before.x - origin.x, y: before.y - origin.y)
        )
        glide.toValue = NSValue(point: .zero)
        glide.isAdditive = true
        glide.duration = Self.duration
        glide.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
        clip.layer?.add(glide, forKey: Self.glideKey)
    }
}

/// Tells a `ThumbnailGlide` which scroll view it is in.
struct ThumbnailGlideAnchor: NSViewRepresentable {
    let glide: ThumbnailGlide

    func makeNSView(context _: Context) -> GlideAnchorNSView {
        let view = GlideAnchorNSView()
        view.glide = glide
        return view
    }

    func updateNSView(_: GlideAnchorNSView, context _: Context) {}
}

final class GlideAnchorNSView: NSView {
    var glide: ThumbnailGlide?

    override func hitTest(_: NSPoint) -> NSView? { nil }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        glide?.attach(to: enclosingScrollView?.contentView)
    }
}
