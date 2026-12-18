import BaeKit
import BaeKitStore
import SwiftUI
import UIKit

/// A bar's track and its fill in the accent, as UIKit draws it for the views
/// that set it from a fast stream or a playback line: the fill stands at a
/// share of the track, runs along it, or moves across it while it has
/// neither. The track is UIKit's progress view, which VoiceOver reads as a
/// progress bar, with the board's track and fill drawn in place of UIKit's.
/// The fill is a layer with only a color and corner radius, which the render
/// server draws, so a new share changes its width and runs no view layout,
/// and a fill that runs or glides is one animation of that width.
final class IosBarTrackView: UIProgressView {
    let thickness: CGFloat
    private let fill: CALayer = StillLayer.make()
    /// The moving fill's share of the track, how long it takes to cross,
    /// and where it stands when it holds still, as the board draws them.
    private static var movingWidth: CGFloat { 0.3 }
    private static var movingDuration: CFTimeInterval { 1.4 }
    private static var stillStart: CGFloat { 0.38 }
    private static var movingKey: String { "moving" }
    private static var runKey: String { "run" }

    /// What the fill does: moves across the track, stands at a share of it,
    /// or follows a playback line's fill on the clock that fill is on.
    private enum Drawn {
        case across
        case stands(Double)
        case follows(BarFill, any LineClock)

        var fill: BarFill? {
            switch self {
            case .across: nil
            case .stands(let share): .stands(share)
            case .follows(let fill, _): fill
            }
        }
    }

    private var drawn = Drawn.across

    /// The fill's share of the track now: nil moves the fill across it.
    var share: Double? {
        get {
            switch drawn {
            case .across: nil
            case .stands(let share): share
            case .follows(let fill, let clock): fill.share(at: clock.mediaTime)
            }
        }
        set { draw(newValue.map { .stands($0) } ?? .across) }
    }

    /// Show a fast value's share: a pushed one glides the fill's width there
    /// from where it is now, when the fill stands at a share; any other shows
    /// at once.
    func show(share: Double?, arrival: FastValueArrival) {
        guard let share, case .stands(let shown) = drawn, bounds.width > 0,
            arrival.glide(from: shown, to: share) == .pushed
        else {
            self.share = share
            return
        }
        guard share != shown else { return }
        drawn = .stands(share)
        FastValueGlide.set(
            fill,
            "bounds.size.width",
            to: bounds.width * CGFloat(share),
            arrival: .pushed
        )
    }

    /// Stand or run as `fill` says, on `clock`.
    func follow(_ fill: BarFill, on clock: any LineClock) {
        draw(.follows(fill, clock))
    }

    private func draw(_ next: Drawn) {
        let changed = next.fill != drawn.fill
        drawn = next
        if changed {
            layOutFill()
        }
    }

    /// The track's own box: UIKit frames a progress view taller than the
    /// track it draws.
    override var accessibilityFrame: CGRect {
        get { UIAccessibility.convertToScreenCoordinates(bounds, in: self) }
        set { super.accessibilityFrame = newValue }
    }

    /// The share done, as VoiceOver reads it; none while the fill moves.
    override var accessibilityValue: String? {
        get {
            share?.formatted(.percent.precision(.fractionLength(0)))
        }
        set { super.accessibilityValue = newValue }
    }

    var accent: UIColor = .clear {
        didSet { colorFill() }
    }

    /// Whether the moving fill stands in place, as it does with Reduce Motion
    /// on: its view sets it while the environment's `clockNow` stops time.
    var holdsStill = false {
        didSet {
            if holdsStill != oldValue {
                layOutFill()
            }
        }
    }

    /// A track `thickness` points high in `track`'s colour, its ends rounded
    /// when `rounded`. The fill's end is rounded with them unless `squareFill`,
    /// and then only the track's ends clip it.
    init(
        thickness: CGFloat,
        rounded: Bool = true,
        squareFill: Bool = false,
        track: Color = Theme.hairline
    ) {
        self.thickness = thickness
        super.init(frame: .zero)
        trackTintColor = .clear
        progressTintColor = .clear
        backgroundColor = UIColor(track)
        clipsToBounds = true
        if rounded {
            layer.cornerRadius = ThemeRadius.bar
            fill.cornerRadius = squareFill ? 0 : ThemeRadius.bar
        }
        // A change of the fill's width, animated or not, keeps its start.
        fill.anchorPoint = CGPoint(x: 0, y: 0.5)
        layer.addSublayer(fill)
        // Core Animation drops a layer's animations while the app is in the
        // background.
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(enteredForeground),
            name: UIApplication.willEnterForegroundNotification,
            object: nil
        )
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// UIKit sizes a progress view to the height this answers, whatever
    /// height its frame is given.
    override func sizeThatFits(_ size: CGSize) -> CGSize {
        CGSize(width: size.width, height: thickness)
    }

    override var intrinsicContentSize: CGSize {
        CGSize(width: UIView.noIntrinsicMetric, height: thickness)
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        layOutFill()
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        layOutFill()
    }

    @objc
    private func enteredForeground() {
        layOutFill()
    }

    /// The accent, which the view's container sets again for each color
    /// scheme.
    private func colorFill() {
        fill.backgroundColor = accent.resolvedColor(with: traitCollection).cgColor
    }

    /// Fill the track as `drawn` says.
    private func layOutFill() {
        let width = bounds.width
        let height = bounds.height
        fill.removeAllAnimations()
        if let motion = drawn.fill {
            fill.frame = CGRect(x: 0, y: 0, width: width * motion.startShare, height: height)
            if let run = motion.animation(
                keyPath: "bounds.size.width",
                value: { width * CGFloat($0) }
            ) {
                fill.add(run, forKey: Self.runKey)
            }
            return
        }
        let moving = width * Self.movingWidth
        fill.frame = CGRect(x: 0, y: 0, width: moving, height: height)
        if holdsStill || UIAccessibility.isReduceMotionEnabled {
            fill.position.x = width * Self.stillStart
            return
        }
        let animation = CABasicAnimation(keyPath: "position.x")
        animation.fromValue = -moving
        animation.toValue = width
        animation.duration = Self.movingDuration
        animation.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
        animation.repeatCount = .infinity
        fill.add(animation, forKey: Self.movingKey)
    }
}
