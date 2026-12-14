import AppKit
import BaeKit
import BaeKitStore
import SwiftUI

/// The plain tile of a picture that is still downloading, pulsing: its opacity
/// goes to 45% and back, 650ms each way. It rests while the person has motion
/// reduced, and while the environment's `clockNow` stops time, as in a shot.
struct PulsingTile: NSViewRepresentable {
    @Environment(\.accessibilityReduceMotion)
    private var reduceMotion
    @Environment(\.clockNow)
    private var clockNow

    func makeNSView(context _: Context) -> PulsingTileNSView {
        PulsingTileNSView()
    }

    func updateNSView(_ view: PulsingTileNSView, context: Context) {
        view.show(
            color: NSColor(
                Theme.missingArt.resolve(in: context.environment)
            )
            .cgColor,
            pulsing: !reduceMotion && clockNow == nil
        )
    }
}

/// The tile itself: a layer with only a color, whose pulse the render server
/// plays, so the app runs nothing for each frame. A click passes through it to
/// the control that holds the picture.
final class PulsingTileNSView: NSView {
    private static let pulseKey = "pulse"

    private let tile: CALayer = StillLayer.make()

    init() {
        super.init(frame: .zero)
        wantsLayer = true
        layer?.addSublayer(tile)
        setAccessibilityElement(false)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func hitTest(_: NSPoint) -> NSView? { nil }

    override func layout() {
        super.layout()
        tile.frame = bounds
    }

    func show(color: CGColor, pulsing: Bool) {
        tile.backgroundColor = color
        guard pulsing else {
            tile.removeAnimation(forKey: Self.pulseKey)
            return
        }
        if tile.animation(forKey: Self.pulseKey) == nil {
            let pulse = CABasicAnimation(keyPath: "opacity")
            pulse.fromValue = 1
            pulse.toValue = 0.45
            pulse.duration = 0.65
            pulse.autoreverses = true
            pulse.repeatCount = .infinity
            pulse.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
            // The tile is made before a window holds it.
            pulse.isRemovedOnCompletion = false
            tile.add(pulse, forKey: Self.pulseKey)
        }
    }
}
