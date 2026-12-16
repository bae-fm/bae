import AppKit
import BaeKit
import BaeKitStore
import SwiftUI

/// The app's one progress bar, built from Core Animation layers that draw
/// nothing themselves: a rounded hairline track, the stretches the caller
/// names in a lighter accent, and an accent fill. The render server draws each
/// layer from its color and corner radius, so a new fraction changes the fill
/// layer's width and nothing draws again, and a fill that runs or glides is
/// one animation of that width, which the render server plays. A host view adds `track` to its
/// layer, places it in `layout()` and sets the colors in `updateLayer()`.
@MainActor
public final class ProgressTrackLayers {
    /// The track, and the parent of the spans and the fill.
    public let track: CALayer = StillLayer.make()
    private let fill: CALayer = StillLayer.make()
    private var spanLayers: [CALayer] = []
    private(set) var spans: [BridgeTrackSpan] = []
    /// The spans' color as `applyColors` last resolved it, for span layers
    /// added after it ran.
    private var spanColor: CGColor?
    /// How the fill moves; `nil` for no fill.
    private var motion: BarFill?
    private static let runKey = "run"

    public init() {
        track.masksToBounds = true
        // A change of the fill's width, animated or not, keeps its start.
        fill.anchorPoint = CGPoint(x: 0, y: 0.5)
        track.addSublayer(fill)
    }

    /// Places the track at `rect` of the host's layer.
    public func place(in rect: CGRect) {
        track.frame = rect
        track.cornerRadius = rect.height / 2
        fill.cornerRadius = rect.height / 2
        placeSpans()
        placeFill()
    }

    /// Fills the track to `fraction`, never narrower than its height; no fill
    /// at zero or for `nil`. The fill takes `fraction` as it comes, with no
    /// clamping: a fraction outside 0 to 1 is a bug in the code that made it.
    public func show(fraction: Double?) {
        show(fraction.map { BarFill.stands($0) })
    }

    /// Fills the track to `fraction` as a fast value arrives: a pushed one
    /// glides the fill's width there from where it is now, when the fill
    /// shows and stands; any other shows at once.
    func show(fraction: Double?, arrival: FastValueArrival) {
        let motion = fraction.map { BarFill.stands($0) }
        guard motion != self.motion else { return }
        guard let fraction, case .stands(let shown) = self.motion,
            track.bounds.width > 0
        else {
            show(motion)
            return
        }
        let arrival = arrival.glide(from: shown, to: fraction)
        guard arrival == .pushed else {
            show(motion)
            return
        }
        self.motion = motion
        FastValueGlide.set(
            fill,
            "bounds.size.width",
            to: fillWidth(fraction),
            arrival: arrival
        )
    }

    /// Fills the track as `motion` says: to a share it stands at, or from
    /// one share to the whole track at a steady speed.
    func show(_ motion: BarFill?) {
        guard motion != self.motion else { return }
        self.motion = motion
        placeFill()
    }

    /// Shows each of `spans`, fractions of the track from its start, under the
    /// fill. A span that starts where a shown one does keeps its layer, and
    /// when the spans are pushed and it ends further on, its end glides
    /// there; a span that appears or goes shows at once.
    func show(spans: [BridgeTrackSpan], arrival: FastValueArrival = .current) {
        guard spans != self.spans else { return }
        // Shown spans never touch, so each starts somewhere of its own.
        var shownByStart = Dictionary(
            uniqueKeysWithValues: spansByStart(self.spans, spanLayers)
        )
        var placed = spans.map { span in
            shownByStart.removeValue(forKey: span.start)
                .map { shown in
                    (layer: shown.layer, grows: span.end > shown.span.end)
                }
        }
        var unused = shownByStart.values.map(\.layer)
        for index in placed.indices where placed[index] == nil {
            placed[index] = (
                layer: unused.popLast() ?? makeSpanLayer(), grows: false
            )
        }
        for layer in unused {
            layer.removeFromSuperlayer()
        }
        let layers = placed.compactMap { $0 }
        self.spans = spans
        spanLayers = layers.map(\.layer)
        for (span, layer) in zip(spans, layers) {
            guard layer.grows, arrival == .pushed else {
                place(span: span, on: layer.layer)
                continue
            }
            FastValueGlide.set(
                layer.layer,
                "bounds.size.width",
                to: track.bounds.width * CGFloat(span.end - span.start),
                arrival: .pushed
            )
        }
    }

    private func makeSpanLayer() -> CALayer {
        let layer: CALayer = StillLayer.make()
        // A change of the span's width, glided or not, keeps its start.
        layer.anchorPoint = CGPoint(x: 0, y: 0.5)
        layer.backgroundColor = spanColor
        track.insertSublayer(layer, below: fill)
        return layer
    }

    /// Colors each layer for `appearance`: the hairline track, the spans in
    /// `spanColor` and the fill in `accent`.
    public func applyColors(
        accent: NSColor,
        spanColor: NSColor? = nil,
        appearance: NSAppearance
    ) {
        appearance.performAsCurrentDrawingAppearance {
            track.backgroundColor = NSColor(Theme.hairline).cgColor
            fill.backgroundColor = accent.cgColor
            self.spanColor = spanColor?.cgColor
            for layer in spanLayers {
                layer.backgroundColor = self.spanColor
            }
        }
    }

    /// Sets the fill's width for now, and replaces its animation; the host
    /// runs this again after Core Animation drops animations, as it does when
    /// the view leaves its window.
    private func placeFill() {
        fill.removeAllAnimations()
        let bounds = track.bounds
        let width = fillWidth
        guard let motion, motion != .stands(0) else {
            fill.isHidden = true
            return
        }
        fill.isHidden = false
        fill.frame = CGRect(
            x: 0,
            y: 0,
            width: width(motion.startShare),
            height: bounds.height
        )
        guard bounds.width > 0,
            let run =
                motion
                .animation(
                    keyPath: "bounds.size.width",
                    atLeast: Double(bounds.height / bounds.width),
                    value: width
                )
        else {
            return
        }
        fill.add(run, forKey: Self.runKey)
    }

    /// The fill's width at `share` of the track, never narrower than its
    /// height.
    private func fillWidth(_ share: Double) -> CGFloat {
        max(track.bounds.width * CGFloat(share), track.bounds.height)
    }

    private func placeSpans() {
        for (layer, span) in zip(spanLayers, spans) {
            place(span: span, on: layer)
        }
    }

    /// Places `span` on `layer` at once.
    private func place(span: BridgeTrackSpan, on layer: CALayer) {
        let bounds = track.bounds
        layer.removeAllAnimations()
        layer.cornerRadius = bounds.height / 2
        layer.frame = CGRect(
            x: bounds.width * CGFloat(span.start),
            y: 0,
            width: bounds.width * CGFloat(span.end - span.start),
            height: bounds.height
        )
    }
}

/// Each shown span by where it starts, with the layer that shows it.
private func spansByStart(
    _ spans: [BridgeTrackSpan],
    _ layers: [CALayer]
) -> [(Double, (span: BridgeTrackSpan, layer: CALayer))] {
    zip(spans, layers).map { ($0.start, (span: $0, layer: $1)) }
}

/// The shared progress bar: a fill for 0...1, or for `nil` a marching pill
/// animated by Core Animation so nothing ticks the view hierarchy. A new
/// fraction changes one layer's width (`ProgressTrackLayers`).
public class ProgressTrackNSView: NSView {
    /// Height of the drawn track and of the view, as the design system's
    /// progress bar draws it.
    public static let trackHeight: CGFloat = 4

    var height: CGFloat { Self.trackHeight }

    /// The fraction the bar shows, set at once.
    public var progress: Double? {
        get { shown }
        set { show(newValue, arrival: .current) }
    }

    private var shown: Double?

    /// Show a fast value's fraction: a pushed one glides the fill there.
    public func show(_ fraction: Double?, arrival: FastValueArrival) {
        guard fraction != shown else { return }
        shown = fraction
        bar.show(fraction: fraction, arrival: arrival)
        updateIndeterminateLayer()
    }

    fileprivate let bar = ProgressTrackLayers()
    private let indeterminateClip: CALayer = StillLayer.make()
    private let indeterminatePill: CALayer = StillLayer.make()
    private static let marchAnimationKey = "march"
    /// The marching pill's width as a share of the track, as the design
    /// system's moving piece draws it.
    private static let pillShare: CGFloat = 0.3
    /// Where the still pill starts, as a share of the track, as the design
    /// system's piece stands with its motion off.
    private static let stillStart: CGFloat = 0.38

    public var accent: NSColor {
        didSet { needsDisplay = true }
    }

    /// Whether the marching pill stands still where the design system's
    /// still piece stands, as it does while the environment's `clockNow`
    /// stops time in a shot.
    public var holdsStill = false {
        didSet {
            if holdsStill != oldValue { updateIndeterminateLayer() }
        }
    }

    public init(
        progress: Double?,
        accent: NSColor
    ) {
        shown = progress
        self.accent = accent
        super.init(frame: .zero)
        wantsLayer = true
        layer?.addSublayer(bar.track)
        bar.show(fraction: progress)

        indeterminateClip.masksToBounds = true
        indeterminateClip.addSublayer(indeterminatePill)
    }

    @available(*, unavailable)
    public required init?(coder _: NSCoder) {
        fatalError()
    }

    public override func isAccessibilityElement() -> Bool { true }

    public override func accessibilityRole() -> NSAccessibility.Role? {
        .progressIndicator
    }

    /// The percent done; none while the length is unknown.
    public override func accessibilityValue() -> Any? {
        progress.map { Int(AccessibilityPercentage.percent(for: $0)) }
    }

    public override var intrinsicContentSize: NSSize {
        NSSize(width: NSView.noIntrinsicMetric, height: height)
    }

    private var trackRect: NSRect {
        NSRect(
            x: 0,
            y: (bounds.height - height) / 2,
            width: bounds.width,
            height: height
        )
    }

    public override var wantsUpdateLayer: Bool { true }

    /// Colors the layers; runs when the accent or the appearance changes,
    /// never for a new fraction.
    public override func updateLayer() {
        bar.applyColors(accent: accent, appearance: effectiveAppearance)
        effectiveAppearance.performAsCurrentDrawingAppearance {
            indeterminatePill.backgroundColor = accent.cgColor
        }
    }

    public override func layout() {
        super.layout()
        bar.place(in: trackRect)
        updateIndeterminateLayer()
    }

    // MARK: - Indeterminate marching pill

    /// Puts the pill in the layer tree exactly while `progress` is nil,
    /// including a view made with nil, whose `didSet` never runs.
    private func updateIndeterminateLayer() {
        guard progress == nil else {
            indeterminatePill.removeAnimation(
                forKey: Self.marchAnimationKey
            )
            indeterminateClip.removeFromSuperlayer()
            return
        }
        if indeterminateClip.superlayer == nil {
            layer?.addSublayer(indeterminateClip)
        }
        guard bounds.width > 0 else {
            return
        }
        let track = trackRect
        indeterminateClip.frame = track
        indeterminateClip.cornerRadius = track.height / 2
        let pillWidth = max(track.width * Self.pillShare, track.height)
        indeterminatePill.frame = CGRect(
            x: holdsStill ? track.width * Self.stillStart : 0,
            y: 0,
            width: pillWidth,
            height: track.height
        )
        indeterminatePill.cornerRadius = track.height / 2

        indeterminatePill.removeAnimation(forKey: Self.marchAnimationKey)
        guard !holdsStill else { return }
        let march = CABasicAnimation(keyPath: "position.x")
        march.fromValue = -pillWidth / 2
        march.toValue = track.width + pillWidth / 2
        march.duration = 1.4
        march.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
        march.repeatCount = .infinity
        indeterminatePill.add(march, forKey: Self.marchAnimationKey)
    }
}

/// The progress bar of a playback position: its fill runs along the playback
/// line, and screen readers hear the percent it has reached.
public final class PlaybackTrackNSView: ProgressTrackNSView {
    public var fill: BarFill = .stands(0) {
        didSet { bar.show(fill) }
    }

    private let clock: any LineClock

    public init(accent: NSColor, clock: any LineClock) {
        self.clock = clock
        super.init(progress: 0, accent: accent)
    }

    public override func accessibilityValue() -> Any? {
        Int(
            AccessibilityPercentage.percent(
                for: fill.share(at: clock.mediaTime)
            )
        )
    }

    /// A view back in a window places its fill again, with its animation.
    public override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        needsLayout = true
    }
}

/// SwiftUI wrapper for a bar on its own; `MacProgressLine` draws one with text.
public struct ProgressTrackBar: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    /// 0...1 for a determinate fill; nil for the indeterminate marching pill.
    var progress: Double?

    public init(
        progress: Double? = nil
    ) {
        self.progress = progress
    }

    public func makeNSView(context _: Context) -> ProgressTrackNSView {
        let view = ProgressTrackNSView(progress: progress, accent: fill)
        view.holdsStill = clockNow != nil
        return view
    }

    public func updateNSView(_ view: ProgressTrackNSView, context _: Context) {
        view.accent = fill
        view.holdsStill = clockNow != nil
        view.progress = progress
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }

    public func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView _: ProgressTrackNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.width ?? 0,
            height: ProgressTrackNSView.trackHeight
        )
    }
}
