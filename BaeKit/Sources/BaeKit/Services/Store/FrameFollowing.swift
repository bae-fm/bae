import Foundation
import QuartzCore

#if os(macOS)
    import AppKit

    /// The native view a `FrameFollowing` reads on the display of.
    public typealias FollowingView = NSView
#else
    import UIKit

    /// The native view a `FrameFollowing` reads on the display of.
    public typealias FollowingView = UIView
#endif

/// A native view's reading of one key of a fast stream on the display's
/// own clock: while the key is moving, the view's display link reads the
/// key's latest value each frame and shows it if it changed; while the
/// key is at rest or holds nothing, nothing runs, and the view shows the
/// key's value once on each pull that names the key. Values arriving faster than frames are never
/// all shown; the screen shows the latest one each frame.
@MainActor
public final class FrameFollowing<Value: Sendable & Equatable> {
    private weak var view: FollowingView?
    private let show: (Value?) -> Void
    private var source: LatestSource<Value>?
    private var watch: KeyActivity.Watch?
    private var link: CADisplayLink?
    private lazy var ticker = FrameTicker { [weak self] _ in
        self?.frame()
    }
    /// What was last shown; `.none` until something is.
    private var shown: Value??

    /// Follow on `view`'s display, showing each new value with `show`.
    public init(view: FollowingView, show: @escaping (Value?) -> Void) {
        self.view = view
        self.show = show
    }

    /// Read `source` from now on; a source for the key already read
    /// changes nothing.
    public func follow(_ source: LatestSource<Value>) {
        if let current = self.source, current.isSame(as: source) { return }
        stop()
        self.source = source
        watch = source.stream.activity.watch(source.key) { [weak self] in
            self?.activityChanged()
        }
        activityChanged()
    }

    public func stop() {
        if let source, let watch {
            source.stream.activity.stopWatching(watch)
        }
        link?.invalidate()
        link = nil
        source = nil
        watch = nil
        shown = .none
    }

    /// Start reading each frame as the key starts moving, and stop as it
    /// rests or goes idle, showing what it holds either way.
    private func activityChanged() {
        showLatest()
        let active = source?.moving ?? false
        if active, link == nil, let view {
            let link = Self.displayLink(on: view, target: ticker)
            link.add(to: .main, forMode: .common)
            self.link = link
        }
        else if !active {
            link?.invalidate()
            link = nil
        }
    }

    /// One display frame, as the display link runs it: show the key's
    /// latest value if it changed. A view runs one itself to show at once
    /// what it just did to the key, such as a seek; a test's hosted
    /// window is past every display, where no link runs, so the test
    /// runs its frames itself.
    public func frame() {
        showLatest()
    }

    /// A display link that runs `target`'s frame: on a Mac the link of
    /// `view`'s display, which follows the view between displays; on iOS
    /// the main screen's.
    private static func displayLink(
        on view: FollowingView,
        target: FrameTicker
    ) -> CADisplayLink {
        #if os(macOS)
            view.displayLink(
                target: target,
                selector: #selector(FrameTicker.frame(_:))
            )
        #else
            CADisplayLink(
                target: target,
                selector: #selector(FrameTicker.frame(_:))
            )
        #endif
    }

    /// Show the key's latest value if it changed.
    private func showLatest() {
        let latest = source?.latest
        if case .some(let value) = shown, value == latest { return }
        shown = .some(latest)
        show(latest)
    }
}

/// The display link's target, which a generic class can't be: it runs `tick`
/// with the frame's time, on `CACurrentMediaTime`'s clock.
public final class FrameTicker: NSObject {
    private let tick: @MainActor (CFTimeInterval) -> Void

    public init(tick: @escaping @MainActor (CFTimeInterval) -> Void) {
        self.tick = tick
    }

    @MainActor
    @objc
    public func frame(_ link: CADisplayLink) {
        tick(link.timestamp)
    }
}
