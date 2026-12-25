import QuartzCore

/// The time the springs of one motion begin, in the media time. The springs
/// are added with no begin time, so Core Animation begins them as it shows
/// their commit, and the time is known once it has started them.
public final class SpringBegin: @unchecked Sendable {
    // Set once, on the main actor, and read there: the recorder's facts are
    // Sendable, and the tests that read them run on the main actor.
    public private(set) var time: CFTimeInterval?
    @MainActor
    private var waiting: [@MainActor (CFTimeInterval) -> Void] = []

    public init() {}

    /// Calls `act` with the time: at once when it is known, else as soon as
    /// it is.
    @MainActor
    public func whenKnown(
        _ act: @escaping @MainActor (CFTimeInterval) -> Void
    ) {
        if let time {
            act(time)
        }
        else {
            waiting.append(act)
        }
    }

    /// Learns the time from a marker in `layer`, which begins with the
    /// springs: call it in the turn of the main run loop that adds them, so
    /// that one commit has both.
    @MainActor
    public func read(in layer: CALayer) {
        SpringBeginMarker.add(to: layer) { [self] time in
            self.time = time
            let acts = waiting
            waiting = []
            for act in acts { act(time) }
        }
    }
}

/// Tells when Core Animation began the animations that one commit added with
/// no begin time. Such an animation's `beginTime` gives the time of the
/// commit, and in a commit that resizes the window Core Animation begins it
/// up to about 20 ms after that. The marker is a hidden layer that moves a
/// point a second along x from when the commit's animations begin, and along
/// y from a time the marker knows, so its place tells the one time from the
/// other.
@MainActor
private final class SpringBeginMarker: NSObject, CAAnimationDelegate {
    /// How long the marker moves, in seconds: longer than Core Animation
    /// takes to start it.
    private static let span: CFTimeInterval = 3_600

    // The marker keeps its animation, which keeps this.
    private weak var marker: CALayer?
    private let made: CFTimeInterval
    private let began: @MainActor (CFTimeInterval) -> Void

    private init(
        marker: CALayer,
        made: CFTimeInterval,
        began: @escaping @MainActor (CFTimeInterval) -> Void
    ) {
        self.marker = marker
        self.made = made
        self.began = began
    }

    static func add(
        to layer: CALayer,
        began: @escaping @MainActor (CFTimeInterval) -> Void
    ) {
        let marker = CALayer()
        marker.isHidden = true
        layer.addSublayer(marker)
        let made = CACurrentMediaTime()
        let known = movement(along: "position.y")
        known.beginTime = marker.convertTime(made, from: nil)
        marker.add(known, forKey: "known")
        let springs = movement(along: "position.x")
        springs.delegate = SpringBeginMarker(
            marker: marker,
            made: made,
            began: began
        )
        marker.add(springs, forKey: "springs")
    }

    private static func movement(along keyPath: String) -> CABasicAnimation {
        let movement = CABasicAnimation(keyPath: keyPath)
        movement.fromValue = 0
        movement.toValue = span
        movement.duration = span
        return movement
    }

    nonisolated func animationDidStart(_: CAAnimation) {
        MainActor.assumeIsolated {
            // A marker whose layer has left the window shows no place, and
            // its springs move nothing on screen.
            guard let marker, let place = marker.presentation()?.position
            else { return }
            marker.removeFromSuperlayer()
            began(made + place.y - place.x)
        }
    }
}
