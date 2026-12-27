import BaeKit
import QuartzCore
import os.log

private let springBeginLogger = Logger.bae("SpringBegin")

/// The time the springs of one motion begin, in the media time. The springs
/// are added with no begin time, so Core Animation begins them as it shows
/// their commit, and the time is known once it has started them.
public final class SpringBegin: @unchecked Sendable {
    private enum State {
        /// Core Animation has not started the springs: what waits for the
        /// time.
        case waiting([@MainActor (CFTimeInterval) -> Void])
        case known(CFTimeInterval)
    }

    // Set on the main actor, and read there: the recorder's facts are
    // Sendable, and the tests that read them run on the main actor.
    private var state = State.waiting([])

    /// Learns the time from a marker in `layer`, which begins with the
    /// springs: make it in the turn of the main run loop that adds them, so
    /// that one commit has both. The time stays unknown when the layer leaves
    /// the window before Core Animation starts the springs.
    @MainActor
    public init(in layer: CALayer) {
        SpringBeginMarker.add(to: layer) { [self] time in
            guard case .waiting(let acts) = state else { return }
            state = .known(time)
            for act in acts { act(time) }
        }
    }

    public var time: CFTimeInterval? {
        guard case .known(let time) = state else { return nil }
        return time
    }

    /// Has `add` give layers springs of the motion that begins at this time,
    /// which may have begun. Before the time is known `add` gets nil, so that
    /// the springs begin with their own commit, and gets the time once it is
    /// known, to add them again under the same keys.
    @MainActor
    public func join(
        _ add: @escaping @MainActor (CFTimeInterval?) -> Void
    ) {
        if time == nil { add(nil) }
        whenKnown { add($0) }
    }

    /// Calls `act` with the time: at once when it is known, else as soon as
    /// it is.
    @MainActor
    public func whenKnown(
        _ act: @escaping @MainActor (CFTimeInterval) -> Void
    ) {
        switch state {
        case .known(let time): act(time)
        case .waiting(let acts): state = .waiting(acts + [act])
        }
    }
}

/// Tells when Core Animation began the animations that one commit added with
/// no begin time. Such an animation's `beginTime` gives the time of the
/// commit, and in a commit that resizes the window Core Animation begins it
/// up to about 20 ms after that. The marker is a clock's layer that also ticks
/// along y, from when the commit's animations begin, so its place tells how
/// long before the clock's time that was.
@MainActor
private final class SpringBeginMarker: NSObject, CAAnimationDelegate {
    private let clock: LayerClock
    /// What takes the time, nil once the marker has gone.
    private var began: (@MainActor (CFTimeInterval) -> Void)?

    private init(
        clock: LayerClock,
        began: @escaping @MainActor (CFTimeInterval) -> Void
    ) {
        self.clock = clock
        self.began = began
    }

    static func add(
        to host: CALayer,
        began: @escaping @MainActor (CFTimeInterval) -> Void
    ) {
        let clock = LayerClock(in: host)
        let springs = LayerClock.tick(along: "position.y")
        springs.delegate = SpringBeginMarker(clock: clock, began: began)
        clock.layer?.add(springs, forKey: "springs")
    }

    nonisolated func animationDidStart(_: CAAnimation) {
        MainActor.assumeIsolated {
            guard let layer = clock.layer, let shown = layer.presentation()
            else {
                leave("the marker's layer is in no window")
                return
            }
            let time = layer.convertTime(
                clock.localTime(of: shown, in: layer)
                    - Double(shown.position.y),
                to: nil
            )
            let began = began
            self.began = nil
            clock.remove()
            began?(time)
        }
    }

    nonisolated func animationDidStop(_: CAAnimation, finished _: Bool) {
        MainActor.assumeIsolated {
            if began != nil {
                leave("Core Animation dropped the marker before it started")
            }
        }
    }

    /// Takes the marker out with no time read. The springs that began with it
    /// move nothing on screen: their layers left the window with the marker's.
    private func leave(_ cause: String) {
        springBeginLogger.info(
            "The time a motion's springs began stays unknown: \(cause)"
        )
        began = nil
        clock.remove()
    }
}
