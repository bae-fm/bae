import AppKit
import SwiftUI

/// Makes the next scroll of a scroll view glide: the scroll itself lands at
/// once, and the clip view's layer plays the way there as an additive
/// animation, so the app lays out nothing for each frame.
@MainActor
final class ThumbnailGlide {
    private static let glideKey = "glide"
    private static let duration: CFTimeInterval = 0.2
    /// How long a requested glide waits for its scroll to land.
    private static let patience: CFTimeInterval = 0.5

    private var clip: NSClipView?
    private var origin = CGPoint.zero
    private var requestedAt: CFTimeInterval?
    private var observer: NSObjectProtocol?

    /// Glides the next scroll that lands in the scroll view.
    func request() {
        requestedAt = CACurrentMediaTime()
    }

    fileprivate func attach(to clip: NSClipView?) {
        guard clip !== self.clip else { return }
        observer.map(NotificationCenter.default.removeObserver)
        self.clip = clip
        guard let clip else { return }
        origin = clip.bounds.origin
        clip.postsBoundsChangedNotifications = true
        observer = NotificationCenter.default.addObserver(
            forName: NSView.boundsDidChangeNotification,
            object: clip,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.scrolled() }
        }
    }

    private func scrolled() {
        guard let clip else { return }
        let before = origin
        origin = clip.bounds.origin
        guard let requestedAt,
            CACurrentMediaTime() - requestedAt < Self.patience,
            before != origin
        else { return }
        self.requestedAt = nil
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
