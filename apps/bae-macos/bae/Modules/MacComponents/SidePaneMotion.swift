import AppKit
import BaeKit
import SwiftUI

extension BridgeAlbumGridSpring {
    /// SwiftUI's spring of the shape core gives this one.
    public var spring: Spring {
        let shape = bridgeAlbumGridSpringShape(spring: self)
        return Spring(
            response: Double(shape.response),
            dampingRatio: Double(shape.dampingRatio)
        )
    }
}

/// How the side pane springs in beside the active section and out again.
public enum SidePaneSpring {
    public static let spring = BridgeAlbumGridSpring.pane.spring
}

/// The time the springs of one motion begin, in the media time. A motion that
/// Core Animation begins when it commits the springs' transaction learns the
/// time only after the commit, so the springs are added with no time and the
/// time is set once.
public final class SpringBegin: @unchecked Sendable {
    // Set once, on the main actor, and read there: the recorder's facts are
    // Sendable, and the tests that read them run on the main actor.
    public private(set) var time: CFTimeInterval?

    public init(at time: CFTimeInterval? = nil) {
        self.time = time
    }

    fileprivate func resolve(_ time: CFTimeInterval) {
        self.time = time
    }
}

/// The side pane's motion, which the window tells the views of its content
/// area about: the window lays itself out once for where the pane ends and
/// plays the pane's motion as Core Animation springs, and a view in the
/// content area that moves with the pane adds its own springs on the same
/// spring in the same transaction, so Core Animation begins them all at its
/// commit and the pane and that view move in the same frames.
///
/// A view that cannot move on the compositor (a SwiftUI section, whose layers
/// SwiftUI owns) does not register as a compositor view, and the window then
/// lays it out on each frame of the slide.
@MainActor
public final class SidePaneMotion {
    public init() {}

    /// How many times the window has toggled the pane. A view reads it to
    /// find a toggle it has not seen.
    public private(set) var serial = 0
    /// The time the springs of the last toggle begin: unknown from the
    /// toggle until Core Animation commits the springs, which every spring
    /// of the toggle is added to with no begin time.
    public private(set) var begin = SpringBegin()
    /// How many of the window's springs of the pane have not ended: a toggle
    /// while the pane moves adds one that runs beside the one before.
    private var runningSprings = 0
    /// How many views in the content area move on the compositor with the
    /// pane.
    private var compositorViews = 0

    /// Whether the content area has a view that moves with the pane on the
    /// compositor, so that the window sets the content's final width at
    /// once.
    public var contentMovesOnCompositor: Bool { compositorViews > 0 }

    /// The window toggled the pane: its springs begin when Core Animation
    /// commits the layout of the toggle.
    public func toggled() {
        serial += 1
        begin = SpringBegin()
        runningSprings += 1
    }

    /// Core Animation ran the completion of one of the window's springs of
    /// the pane.
    public func springEnded() {
        runningSprings -= 1
    }

    /// Reads the begin time of `layer`'s spring `key`, which was added to the
    /// layer with no begin time, once Core Animation has committed it, sets
    /// `begin` to it and calls `resolved` with it, or with nil when the layer
    /// has no spring under `key`, which the caller reports. However long the
    /// main thread took to lay the window out, the screen shows the springs
    /// from this time, so the whole slide is on screen.
    public static func resolve(
        _ begin: SpringBegin,
        from layer: CALayer,
        key: String,
        resolved: @escaping @MainActor (CFTimeInterval?) -> Void
    ) {
        // Core Animation commits in an observer of order 2,000,000.
        let observer = CFRunLoopObserverCreateWithHandler(
            nil,
            CFRunLoopActivity.beforeWaiting.rawValue
                | CFRunLoopActivity.exit.rawValue,
            false,
            2_000_001
        ) { observer, _ in
            CFRunLoopObserverInvalidate(observer)
            MainActor.assumeIsolated {
                guard let animation = layer.animation(forKey: key) else {
                    resolved(nil)
                    return
                }
                let time = layer.convertTime(animation.beginTime, to: nil)
                begin.resolve(time)
                resolved(time)
            }
        }
        CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
    }

    /// Whether the springs of the last toggle still run, which a view that
    /// took no part in the toggle asks when it builds while they run.
    public var isMoving: Bool { runningSprings > 0 }

    /// A view that moves with the pane on the compositor is in the window,
    /// or leaves it.
    public func registerCompositorView() {
        compositorViews += 1
    }

    public func unregisterCompositorView() {
        compositorViews -= 1
    }
}

extension EnvironmentValues {
    /// The window's side pane motion, nil outside the main window.
    @Entry
    public var sidePaneMotion: SidePaneMotion?
}
