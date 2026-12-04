import AppKit
import BaeKit
import SwiftUI

/// The app's one progress bar, built from Core Animation layers that draw
/// nothing themselves: a rounded hairline track, the stretches the caller
/// names in a lighter accent, and an accent fill. The render server draws each
/// layer from its color and corner radius, so a new fraction changes the fill
/// layer's width and nothing draws again. A host view adds `track` to its
/// layer, places it in `layout()` and sets the colors in `updateLayer()`.
@MainActor
final class ProgressTrackLayers {
    /// The track, and the parent of the spans and the fill.
    let track = CALayer()
    private let fill = CALayer()
    private var spanLayers: [CALayer] = []
    private var spans: [BridgeTrackSpan] = []
    /// The spans' color as `applyColors` last resolved it, for span layers
    /// added after it ran.
    private var spanColor: CGColor?
    private var fraction: Double?

    init() {
        track.masksToBounds = true
        track.addSublayer(fill)
    }

    /// Places the track at `rect` of the host's layer.
    func place(in rect: CGRect) {
        withoutAnimation {
            track.frame = rect
            track.cornerRadius = rect.height / 2
            fill.cornerRadius = rect.height / 2
            placeSpans()
            placeFill()
        }
    }

    /// Fills the track to `fraction`, never narrower than its height; no fill
    /// at zero or for `nil`. The fill takes `fraction` as it comes, with no
    /// clamping: a fraction outside 0 to 1 is a bug in the code that made it.
    func show(fraction: Double?) {
        guard fraction != self.fraction else { return }
        self.fraction = fraction
        withoutAnimation { placeFill() }
    }

    /// Shows each of `spans`, fractions of the track from its start, under the
    /// fill. The layers of earlier spans are reused.
    func show(spans: [BridgeTrackSpan]) {
        guard spans != self.spans else { return }
        self.spans = spans
        withoutAnimation {
            while spanLayers.count < spans.count {
                let layer = CALayer()
                layer.backgroundColor = spanColor
                track.insertSublayer(layer, below: fill)
                spanLayers.append(layer)
            }
            while spanLayers.count > spans.count {
                spanLayers.removeLast().removeFromSuperlayer()
            }
            placeSpans()
        }
    }

    /// Colors each layer for `appearance`: the hairline track, the spans in
    /// `spanColor` and the fill in `accent`.
    func applyColors(
        accent: NSColor,
        spanColor: NSColor? = nil,
        appearance: NSAppearance
    ) {
        withoutAnimation {
            appearance.performAsCurrentDrawingAppearance {
                track.backgroundColor = NSColor(Theme.hairline).cgColor
                fill.backgroundColor = accent.cgColor
                self.spanColor = spanColor?.cgColor
                for layer in spanLayers {
                    layer.backgroundColor = self.spanColor
                }
            }
        }
    }

    private func placeFill() {
        let bounds = track.bounds
        guard let fraction, fraction > 0 else {
            fill.isHidden = true
            return
        }
        fill.isHidden = false
        fill.frame = CGRect(
            x: 0,
            y: 0,
            width: max(bounds.width * CGFloat(fraction), bounds.height),
            height: bounds.height
        )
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

    private func withoutAnimation(_ change: () -> Void) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        change()
        CATransaction.commit()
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

    private let bar = ProgressTrackLayers()
    private let indeterminateClip = CALayer()
    private let indeterminatePill = CALayer()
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
