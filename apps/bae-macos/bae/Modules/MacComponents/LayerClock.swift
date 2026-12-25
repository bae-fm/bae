import QuartzCore

/// A hidden layer whose presentation tells the time at which Core Animation
/// evaluates the presentation layers, which can differ from
/// `CACurrentMediaTime`: in a display link callback that ran 8 ms after its
/// frame, behind other work of the main run loop, the presentations showed the
/// springs as they stood 7 ms before the read. The layer moves along x from 0
/// to `period` in each period, linearly, from when the clock was made, and
/// every presentation read in the same moment shows the same time. The layer
/// that the clock stands in keeps the clock's layer.
@MainActor
public struct LayerClock {
    /// The clock's period, in seconds: longer than a turn of the main run
    /// loop can run before it reads the clock, and short enough that the
    /// position keeps a microsecond.
    private static let period: CFTimeInterval = 10
    /// The clock's layer, nil once the layer it stood in has gone.
    public private(set) weak var layer: CALayer?
    /// When the clock was made, in the time of its layer.
    private let start: CFTimeInterval

    public init(in host: CALayer) {
        let layer = CALayer()
        layer.isHidden = true
        host.addSublayer(layer)
        start = layer.convertTime(CACurrentMediaTime(), from: nil)
        let tick = Self.tick(along: "position.x")
        tick.beginTime = start
        layer.add(tick, forKey: "clock")
        self.layer = layer
    }

    /// A movement of a point a second along `keyPath`, from 0 again after each
    /// period.
    static func tick(along keyPath: String) -> CABasicAnimation {
        let tick = CABasicAnimation(keyPath: keyPath)
        tick.fromValue = 0
        tick.toValue = period
        tick.duration = period
        tick.repeatCount = .infinity
        return tick
    }

    /// The time that `shown`, a presentation of the clock's layer, shows, in
    /// the time of `layer`, the clock's layer.
    func localTime(of shown: CALayer, in layer: CALayer) -> CFTimeInterval {
        let now = layer.convertTime(CACurrentMediaTime(), from: nil)
        return now - age(of: shown, at: now)
    }

    /// How long before `now`, in the layer's time, the presentation `shown`
    /// was read, negative for a read of a later time; less than half a period
    /// either way.
    private func age(of shown: CALayer, at now: CFTimeInterval)
        -> CFTimeInterval
    {
        remainder(now - start - Double(shown.position.x), Self.period)
    }

    public func remove() {
        layer?.removeFromSuperlayer()
    }
}

#if DEBUG
    /// What the recorder of the grid's motion asks of the clock it keeps.
    extension LayerClock {
        /// The time, on `CACurrentMediaTime`'s clock, at which Core Animation
        /// reads the presentation layers now, before or after
        /// `CACurrentMediaTime`; nil until the window has committed the clock.
        public func time() -> CFTimeInterval? {
            guard let layer, let shown = layer.presentation() else {
                return nil
            }
            let now = CACurrentMediaTime()
            return now - age(of: shown, at: layer.convertTime(now, from: nil))
        }

        /// Whether the clock stands in `host`.
        public func isIn(_ host: CALayer) -> Bool {
            layer?.superlayer === host
        }
    }
#endif
