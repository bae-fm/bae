import AppKit
import BaeKit
import SwiftUI

/// The app's one progress bar, built from Core Animation layers that draw
/// nothing themselves: a rounded hairline track, the stretches the caller
/// names in a lighter accent, and an accent fill. The render server draws each
/// layer from its color and corner radius, so a new fraction changes the fill
/// layer's width and nothing draws again, and a fill that runs is one
/// animation of that width, which the render server plays. A host view adds `track` to its
/// layer, places it in `layout()` and sets the colors in `updateLayer()`.
@MainActor
final class ProgressTrackLayers {
    /// The track, and the parent of the spans and the fill.
    let track: CALayer = StillLayer.make()
    private let fill: CALayer = StillLayer.make()
    private var spanLayers: [CALayer] = []
    private var spans: [BridgeTrackSpan] = []
    /// The spans' color as `applyColors` last resolved it, for span layers
    /// added after it ran.
    private var spanColor: CGColor?
    /// How the fill moves; `nil` for no fill.
    private var motion: BarFill?
    private static let runKey = "run"

    init() {
        track.masksToBounds = true
        // A change of the fill's width, animated or not, keeps its start.
        fill.anchorPoint = CGPoint(x: 0, y: 0.5)
        track.addSublayer(fill)
    }

    /// Places the track at `rect` of the host's layer.
    func place(in rect: CGRect) {
        track.frame = rect
        track.cornerRadius = rect.height / 2
        fill.cornerRadius = rect.height / 2
        placeSpans()
        placeFill()
    }

    /// Fills the track to `fraction`, never narrower than its height; no fill
    /// at zero or for `nil`. The fill takes `fraction` as it comes, with no
    /// clamping: a fraction outside 0 to 1 is a bug in the code that made it.
    func show(fraction: Double?) {
        show(fraction.map { BarFill.stands($0) })
    }

    /// Fills the track as `motion` says: to a share it stands at, or from
    /// one share to the whole track at a steady speed.
    func show(_ motion: BarFill?) {
        guard motion != self.motion else { return }
        self.motion = motion
        placeFill()
    }

    /// Shows each of `spans`, fractions of the track from its start, under the
    /// fill. The layers of earlier spans are reused.
    func show(spans: [BridgeTrackSpan]) {
        guard spans != self.spans else { return }
        self.spans = spans
        while spanLayers.count < spans.count {
            let layer: CALayer = StillLayer.make()
            layer.backgroundColor = spanColor
            track.insertSublayer(layer, below: fill)
            spanLayers.append(layer)
        }
        while spanLayers.count > spans.count {
            spanLayers.removeLast().removeFromSuperlayer()
        }
        placeSpans()
    }

    /// Colors each layer for `appearance`: the hairline track, the spans in
    /// `spanColor` and the fill in `accent`.
    func applyColors(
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
        fill.removeAnimation(forKey: Self.runKey)
        let bounds = track.bounds
        let width = { (share: Double) in
            max(bounds.width * CGFloat(share), bounds.height)
        }
        let share: Double
        switch motion {
        case nil, .stands(0):
            fill.isHidden = true
            return
        case .stands(let stood): share = stood
        case .runs(let from, _, _): share = from
        }
        fill.isHidden = false
        fill.frame = CGRect(
            x: 0,
            y: 0,
            width: width(share),
            height: bounds.height
        )
        guard bounds.width > 0,
            let run = motion?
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

    private func placeSpans() {
        let bounds = track.bounds
        for (layer, span) in zip(spanLayers, spans) {
            layer.cornerRadius = bounds.height / 2
            layer.frame = CGRect(
                x: bounds.width * CGFloat(span.start),
                y: 0,
                width: bounds.width * CGFloat(span.end - span.start),
                height: bounds.height
            )
        }
    }
}

/// The shared progress bar: a fill for 0...1, or for `nil` a marching pill
/// animated by Core Animation so nothing ticks the view hierarchy. A new
/// fraction changes one layer's width (`ProgressTrackLayers`).
class ProgressTrackNSView: NSView {
    /// Height of the drawn track and of the view, as the design system's
    /// progress bar draws it.
    static let trackHeight: CGFloat = 4

    var height: CGFloat { Self.trackHeight }

    var progress: Double? {
        didSet {
            if progress != oldValue {
                bar.show(fraction: progress)
                updateIndeterminateLayer()
            }
        }
    }

    fileprivate let bar = ProgressTrackLayers()
    private let indeterminateClip: CALayer = StillLayer.make()
    private let indeterminatePill: CALayer = StillLayer.make()
    private static let marchAnimationKey = "march"

    var accent: NSColor {
        didSet { needsDisplay = true }
    }

    init(
        progress: Double?,
        accent: NSColor
    ) {
        self.progress = progress
        self.accent = accent
        super.init(frame: .zero)
        wantsLayer = true
        layer?.addSublayer(bar.track)
        bar.show(fraction: progress)

        indeterminateClip.masksToBounds = true
        indeterminateClip.addSublayer(indeterminatePill)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func isAccessibilityElement() -> Bool { true }

    override func accessibilityRole() -> NSAccessibility.Role? {
        .progressIndicator
    }

    /// The percent done; none while the length is unknown.
    override func accessibilityValue() -> Any? {
        progress.map { Int(AccessibilityPercentage.percent(for: $0)) }
    }

    override var intrinsicContentSize: NSSize {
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

    override var wantsUpdateLayer: Bool { true }

    /// Colors the layers; runs when the accent or the appearance changes,
    /// never for a new fraction.
    override func updateLayer() {
        bar.applyColors(accent: accent, appearance: effectiveAppearance)
        effectiveAppearance.performAsCurrentDrawingAppearance {
            indeterminatePill.backgroundColor = accent.cgColor
        }
    }

    override func layout() {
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
        let pillWidth = max(track.width * 0.35, track.height)
        indeterminatePill.frame = CGRect(
            x: 0,
            y: 0,
            width: pillWidth,
            height: track.height
        )
        indeterminatePill.cornerRadius = track.height / 2

        indeterminatePill.removeAnimation(forKey: Self.marchAnimationKey)
        let march = CABasicAnimation(keyPath: "position.x")
        march.fromValue = -pillWidth / 2
        march.toValue = track.width + pillWidth / 2
        march.duration = 1.4
        march.repeatCount = .infinity
        indeterminatePill.add(march, forKey: Self.marchAnimationKey)
    }
}

/// The progress bar of a playback position: its fill runs along the playback
/// line, and screen readers hear the percent it has reached.
final class PlaybackTrackNSView: ProgressTrackNSView {
    var fill: BarFill = .stands(0) {
        didSet { bar.show(fill) }
    }

    private let clock: any LineClock

    init(accent: NSColor, clock: any LineClock) {
        self.clock = clock
        super.init(progress: 0, accent: accent)
    }

    override func accessibilityValue() -> Any? {
        Int(
            AccessibilityPercentage.percent(
                for: fill.share(at: clock.mediaTime)
            )
        )
    }

    /// A view back in a window places its fill again, with its animation.
    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        needsLayout = true
    }
}

/// SwiftUI wrapper for a bar on its own; `MacProgressLine` draws one with text.
struct ProgressTrackBar: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    /// 0...1 for a determinate fill; nil for the indeterminate marching pill.
    var progress: Double?

    func makeNSView(context _: Context) -> ProgressTrackNSView {
        ProgressTrackNSView(progress: progress, accent: fill)
    }

    func updateNSView(_ view: ProgressTrackNSView, context _: Context) {
        view.accent = fill
        view.progress = progress
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }

    func sizeThatFits(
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
