import AppKit
import SwiftUI

/// A value that a spring moves from `from` to `to`, computed from the time
/// alone, so that every view that reads it at one time reads one value.
struct SpringTrack {
    let spring: Spring
    let from: Double
    let to: Double
    let start: CFTimeInterval
    /// How fast the value moves at `start`, in value units per second.
    let velocity: Double

    init(
        _ spring: Spring,
        from: Double,
        to: Double,
        start: CFTimeInterval,
        velocity: Double = 0
    ) {
        self.spring = spring
        self.from = from
        self.to = to
        self.start = start
        self.velocity = velocity
    }

    private var distance: Double { to - from }

    private func fraction(at time: CFTimeInterval) -> Double {
        spring.value(
            target: 1.0,
            initialVelocity: velocity / distance,
            time: max(0, time - start)
        )
    }

    func value(at time: CFTimeInterval) -> Double {
        guard distance != 0 else { return to }
        return from + distance * fraction(at: time)
    }

    /// The value's speed at `time`, in value units per second.
    func speed(at time: CFTimeInterval) -> Double {
        guard distance != 0 else { return 0 }
        return distance
            * spring.velocity(
                target: 1.0,
                initialVelocity: velocity / distance,
                time: max(0, time - start)
            )
    }

    /// This track as it is, with its spring begun at `time`.
    func restarted(at time: CFTimeInterval) -> SpringTrack {
        SpringTrack(
            spring,
            from: from,
            to: to,
            start: time,
            velocity: velocity
        )
    }

    func isSettled(at time: CFTimeInterval) -> Bool {
        distance == 0 || time - start >= spring.settlingDuration
    }

    /// The share of the way from `from` to `to` that the value has come.
    func reached(at time: CFTimeInterval) -> Double {
        guard distance != 0 else { return 1 }
        return fraction(at: time)
    }
}

/// A motion that begins one frame after its first layout: the first layout
/// of a motion mounts or builds what it moves and can take longer than a
/// frame, so the spring begins at the frame after it and does not use up its
/// first frames.
struct LateStart {
    private enum Phase {
        case idle
        case awaitsLayout
        case awaitsFrame
    }

    private var phase = Phase.idle

    /// A motion has begun and its first layout has not run.
    mutating func begin() {
        phase = .awaitsLayout
    }

    /// The first layout of the motion runs now: whether it is the first.
    mutating func layoutRan() -> Bool {
        guard phase == .awaitsLayout else { return false }
        phase = .awaitsFrame
        return true
    }

    /// Whether the first layout has run and the frame after it has not
    /// come.
    var awaitsFrame: Bool { phase == .awaitsFrame }

    /// A frame comes: whether it is the one after the first layout, which
    /// the spring begins at.
    mutating func frameCame() -> Bool {
        guard phase == .awaitsFrame else { return false }
        phase = .idle
        return true
    }
}

/// The one object that owns a display link, and the time every view that
/// follows it reads. Each tick sets the time and runs each follower in the
/// same callback, so that what the followers move shows in one frame.
@MainActor
final class MotionClock {
    /// What a tick runs: the motions' frames, then their layout.
    typealias Follower = (_ time: CFTimeInterval) -> Void

    private var followers: [ObjectIdentifier: Follower] = [:]
    /// The view whose screen the display link follows.
    private weak var view: NSView?
    /// The display link and the object it calls, which live together.
    private var running: (link: CADisplayLink, target: LinkTarget)?

    /// The side pane's motion, while the pane opens or closes: 0 is closed
    /// and 1 is open. Every view that moves with the pane reads it.
    var paneTrack: SpringTrack?
    /// How far the window last placed the pane, in the same units as
    /// `paneTrack`, so that a view that moves with the pane follows the
    /// frames the window gave it.
    var appliedPaneShare: Double?
    /// How the window's content area stands once the side pane comes to rest,
    /// as the window's last layout pass left it; nil outside the main window,
    /// where the content stands at rest.
    var contentRest: MainContentRest?

    /// The time of the last tick, or of the last `refresh`.
    private(set) var time: CFTimeInterval = CACurrentMediaTime()

    /// The recorder of the window's motion, when a test made one, which
    /// records each tick.
    var recorder: MotionRecorderHandle?

    func attach(to view: NSView) {
        guard self.view !== view else { return }
        self.view = view
        running?.link.invalidate()
        running = nil
        if !followers.isEmpty { startLink() }
    }

    /// Takes the current time as the clock's, for a motion that begins
    /// between two ticks.
    func refresh() {
        time = CACurrentMediaTime()
    }

    /// Runs `follower` on every tick until `stopFollowing`.
    func follow(_ owner: AnyObject, _ follower: @escaping Follower) {
        followers[ObjectIdentifier(owner)] = follower
        startLink()
    }

    func stopFollowing(_ owner: AnyObject) {
        followers[ObjectIdentifier(owner)] = nil
        if followers.isEmpty {
            running?.link.isPaused = true
        }
    }

    private func startLink() {
        if running == nil, let view {
            let target = LinkTarget(self)
            let link = view.displayLink(
                target: target,
                selector: #selector(LinkTarget.tick)
            )
            link.add(to: .main, forMode: .common)
            running = (link, target)
        }
        running?.link.isPaused = false
    }

    /// Runs each follower at `timestamp`, in the display link's callback for
    /// a display frame of `frame` seconds.
    fileprivate func tick(at timestamp: CFTimeInterval, frame: CFTimeInterval) {
        #if DEBUG
            let began = CACurrentMediaTime()
            defer { recorder?.tick(began: began, frame: frame) }
        #endif
        time = timestamp
        for follower in Array(followers.values) {
            follower(time)
        }
        if followers.isEmpty {
            running?.link.isPaused = true
        }
    }

    @MainActor
    private final class LinkTarget: NSObject {
        weak var clock: MotionClock?

        init(_ clock: MotionClock) {
            self.clock = clock
        }

        @objc
        func tick(_ link: CADisplayLink) {
            clock?
                .tick(
                    at: link.targetTimestamp,
                    frame: link.targetTimestamp - link.timestamp
                )
        }
    }
}

extension EnvironmentValues {
    /// The window's clock, nil outside the main window.
    @Entry
    var motionClock: MotionClock?
}
