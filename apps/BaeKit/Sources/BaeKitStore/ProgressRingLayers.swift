import BaeKit
import Foundation
import QuartzCore

/// What a progress ring shows.
public enum RingShare {
    /// The share a stream hands the ring, which the ring glides to. While the
    /// stream holds none, as before it names the key or after a failed read,
    /// the arc turns when `turnsWithoutShare`, and the ring is empty
    /// otherwise.
    case followed(LatestSource<Double>, turnsWithoutShare: Bool)
    /// The share the ring's view gives it, which shows at once.
    case fixed(Double)
    /// No share: the arc turns.
    case turning
}

/// The progress ring that the Mac and the phone apps draw, built from Core
/// Animation layers: a hairline track and, over it, an accent stroke with
/// round ends that fills clockwise from the top, or an arc of a quarter that
/// turns. A stream's new share glides the stroke there and the turn is one
/// repeating animation, so the render server plays both and the app runs
/// nothing between values. A host view adds `track` and `fill` to its layer,
/// places them in `layoutSubviews()` or `layout()` and sets their colors.
@MainActor
public final class ProgressRingLayers {
    /// The box the desktop apps draw the ring in. The ring's other measures
    /// are those of this box, and scale with the box it is placed in.
    public nonisolated static let side: CGFloat = 16
    /// The stroke's width in that box.
    public nonisolated static let lineWidth: CGFloat = 1.75
    private static let radius: CGFloat = 6.25
    /// How much of the circle the turning arc covers.
    private static let arcShare: CGFloat = 0.25
    /// One turn of the arc.
    private static let turnDuration: CFTimeInterval = 0.8
    /// One turn of the arc with reduced motion, which it takes in
    /// `reducedSteps` steps.
    private static let reducedTurnDuration: CFTimeInterval = 2.4
    private static let reducedSteps = 8
    private static let turnKey = "turn"
    /// A full turn clockwise on screen. AppKit's layers have y up, where a
    /// positive angle turns the other way.
    #if canImport(AppKit)
        private static let fullTurn = -2 * Double.pi
        private static let clockwisePath = true
        private static let top = Double.pi / 2
    #else
        private static let fullTurn = 2 * Double.pi
        private static let clockwisePath = false
        private static let top = -Double.pi / 2
    #endif

    public let track: CAShapeLayer = StillLayer.make()
    public let fill: CAShapeLayer = StillLayer.make()
    private lazy var following = ValueFollowing<Double> {
        [weak self] share, arrival in
        self?.draw(share, arrival: arrival)
    }
    /// The share the stroke shows; nil while the ring is empty or turns.
    private var shown: Double?
    /// Whether the ring turns its arc while it has no share.
    private var turnsWithoutShare = false
    private var turns = false

    /// Whether the turning arc stands still, as in a shot.
    public var holdsStill = false {
        didSet {
            if holdsStill != oldValue {
                restartTurn()
            }
        }
    }
    /// Whether the system reduces motion: the arc turns in steps.
    public var reducesMotion = false {
        didSet {
            if reducesMotion != oldValue {
                restartTurn()
            }
        }
    }

    public init() {
        for ring in [track, fill] {
            ring.fillColor = nil
        }
        fill.lineCap = .round
        fill.strokeEnd = 0
    }

    /// Places the ring in `bounds` of the host's layer.
    public func place(in bounds: CGRect) {
        let box = min(bounds.width, bounds.height)
        let scale = box / Self.side
        let path = CGMutablePath()
        path.addArc(
            center: CGPoint(x: box / 2, y: box / 2),
            radius: Self.radius * scale,
            startAngle: Self.top,
            endAngle: Self.clockwisePath
                ? Self.top - 2 * .pi : Self.top + 2 * .pi,
            clockwise: Self.clockwisePath
        )
        for ring in [track, fill] {
            ring.bounds = CGRect(x: 0, y: 0, width: box, height: box)
            ring.position = CGPoint(x: bounds.midX, y: bounds.midY)
            ring.lineWidth = Self.lineWidth * scale
            ring.path = path
        }
    }

    /// Show `content`, following its stream when it has one. A stream it
    /// already follows shows each value the stream hands it.
    public func show(_ content: RingShare) {
        switch content {
        case .followed(let source, let turnsWithoutShare):
            let changed = turnsWithoutShare != self.turnsWithoutShare
            self.turnsWithoutShare = turnsWithoutShare
            following.follow(source)
            if changed, shown == nil {
                draw(source.latest, arrival: .current)
            }
        case .fixed(let share):
            following.stop()
            turnsWithoutShare = false
            draw(share, arrival: .current)
        case .turning:
            following.stop()
            turnsWithoutShare = true
            draw(nil, arrival: .current)
        }
    }

    /// Show the share of a step that its view follows itself, which glides
    /// there as `arrival` says; nil, as for a step that counts nothing, turns
    /// the arc.
    public func show(step share: Double?, arrival: FastValueArrival) {
        following.stop()
        turnsWithoutShare = true
        draw(share, arrival: arrival)
    }

    public func stopFollowing() {
        following.stop()
    }

    /// Start the turn again where the arc turns: Core Animation drops a
    /// layer's animations as its view leaves its window and while the app is
    /// in the background.
    public func restartTurn() {
        fill.removeAnimation(forKey: Self.turnKey)
        turn()
    }

    private func draw(_ share: Double?, arrival: FastValueArrival) {
        turns = share == nil && turnsWithoutShare
        if turns {
            shown = nil
            FastValueGlide.set(
                fill,
                "strokeEnd",
                to: Self.arcShare,
                arrival: .current
            )
            turn()
            return
        }
        fill.removeAnimation(forKey: Self.turnKey)
        let clamped = min(max(share ?? 0, 0), 1)
        // With reduced motion a new share shows at once.
        let arrival =
            reducesMotion ? .current : arrival.glide(from: shown, to: clamped)
        shown = share
        FastValueGlide.set(
            fill,
            "strokeEnd",
            to: CGFloat(clamped),
            arrival: arrival
        )
    }

    /// Turn the arc, when it turns and may move and no turn runs.
    private func turn() {
        guard turns, !holdsStill, fill.animation(forKey: Self.turnKey) == nil
        else { return }
        let animation: CAPropertyAnimation
        if reducesMotion {
            let steps = CAKeyframeAnimation(keyPath: "transform.rotation.z")
            steps.calculationMode = .discrete
            steps.values = (0..<Self.reducedSteps)
                .map {
                    Self.fullTurn * Double($0) / Double(Self.reducedSteps)
                }
            steps.keyTimes = (0...Self.reducedSteps)
                .map {
                    NSNumber(value: Double($0) / Double(Self.reducedSteps))
                }
            steps.duration = Self.reducedTurnDuration
            animation = steps
        }
        else {
            let turn = CABasicAnimation(keyPath: "transform.rotation.z")
            turn.fromValue = 0
            turn.toValue = Self.fullTurn
            turn.duration = Self.turnDuration
            animation = turn
        }
        animation.repeatCount = .infinity
        animation.isRemovedOnCompletion = false
        fill.add(animation, forKey: Self.turnKey)
    }
}
