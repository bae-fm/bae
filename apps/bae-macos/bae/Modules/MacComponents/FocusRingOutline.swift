import AppKit
import BaeKit
import SwiftUI

/// A capsule's one point accent outline, which fades in and out over 150 ms as
/// `shown` changes.
struct FocusRingOutline: NSViewRepresentable {
    let shown: Bool

    func makeNSView(context _: Context) -> FocusRingOutlineNSView {
        FocusRingOutlineNSView()
    }

    func updateNSView(_ view: FocusRingOutlineNSView, context: Context) {
        view.show(
            shown,
            color: NSColor(
                context.environment.accentChoice.color(
                    in: context.environment.colorScheme
                )
            )
            .cgColor
        )
    }
}

/// The outline itself: a layer with only a border, whose fade the render
/// server plays, so the app lays out nothing for each frame. A click passes
/// through it to the field.
final class FocusRingOutlineNSView: NSView {
    private static let fadeKey = "fade"

    private let outline: CALayer = StillLayer.make()
    /// What the outline shows, `nil` before the first value, which shows at
    /// once: a field that appears focused draws its ring without a fade.
    private var shown: Bool?

    init() {
        super.init(frame: .zero)
        wantsLayer = true
        outline.borderWidth = 1
        layer?.addSublayer(outline)
        setAccessibilityElement(false)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func hitTest(_: NSPoint) -> NSView? { nil }

    override func layout() {
        super.layout()
        outline.frame = bounds
        outline.cornerRadius = bounds.height / 2
    }

    func show(_ shown: Bool, color: CGColor) {
        outline.borderColor = color
        guard shown != self.shown else { return }
        let fades = self.shown != nil
        self.shown = shown
        let from = (outline.presentation() ?? outline).opacity
        outline.opacity = shown ? 1 : 0
        guard fades else { return }
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = from
        fade.toValue = outline.opacity
        fade.duration = 0.15
        fade.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
        outline.add(fade, forKey: Self.fadeKey)
    }
}
