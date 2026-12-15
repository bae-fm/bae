import AppKit
import BaeKit
import SwiftUI

/// The strong accent fill under a button that something is dragged over: it
/// fades in and grows while `targeted`, and fades out and shrinks back when
/// not. The render server plays both, so the app lays out nothing for each
/// frame.
struct DropTargetFill: NSViewRepresentable {
    let targeted: Bool
    let cornerRadius: CGFloat

    func makeNSView(context _: Context) -> DropTargetFillNSView {
        DropTargetFillNSView(cornerRadius: cornerRadius)
    }

    func updateNSView(_ view: DropTargetFillNSView, context: Context) {
        view.show(
            color: NSColor(
                context.environment.accentChoice.color(
                    in: context.environment.colorScheme
                )
            )
            .withAlphaComponent(ThemeOpacity.tintStrong).cgColor,
            targeted: targeted
        )
    }
}

/// A layer with only a color and a corner radius. A click passes through it
/// to the button.
final class DropTargetFillNSView: NSView {
    private static let growKey = "grow"
    /// How large the fill is while a drag is over the button.
    private static let grown: CGFloat = 1.15

    private let fill: CALayer = StillLayer.make()
    private var targeted = false

    init(cornerRadius: CGFloat) {
        super.init(frame: .zero)
        wantsLayer = true
        fill.cornerRadius = cornerRadius
        fill.cornerCurve = .continuous
        fill.opacity = 0
        layer?.addSublayer(fill)
        setAccessibilityElement(false)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func hitTest(_: NSPoint) -> NSView? { nil }

    override func layout() {
        super.layout()
        fill.frame = bounds
    }

    func show(color: CGColor, targeted wanted: Bool) {
        fill.backgroundColor = color
        guard wanted != targeted else { return }
        targeted = wanted
        let opacity: Float = wanted ? 1 : 0
        let scale = wanted ? Self.grown : 1
        let shownOpacity = fill.presentation()?.opacity ?? fill.opacity
        let shownScale =
            (fill.presentation()?.value(forKeyPath: "transform.scale")
                as? CGFloat)
            ?? (wanted ? 1 : Self.grown)
        fill.opacity = opacity
        fill.transform = CATransform3DMakeScale(scale, scale, 1)
        guard window != nil else { return }
        for (path, from, to) in [
            ("opacity", CGFloat(shownOpacity), CGFloat(opacity)),
            ("transform.scale", shownScale, scale),
        ] {
            let animation = CABasicAnimation(keyPath: path)
            animation.fromValue = from
            animation.toValue = to
            animation.duration = 0.15
            animation.timingFunction = CAMediaTimingFunction(
                name: .easeInEaseOut
            )
            fill.add(animation, forKey: "\(Self.growKey).\(path)")
        }
    }
}
