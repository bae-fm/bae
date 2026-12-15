import AppKit
import BaeKit
import SwiftUI

/// The accent fill that flashes over a row a jump arrives at: it shows at the
/// strong tint and fades out over three seconds, again from each flash.
public struct FlashFill: NSViewRepresentable {
    /// The flashes the row has had. Each new number flashes once.
    private let flashes: Int
    private let cornerRadius: CGFloat

    public init(flashes: Int, cornerRadius: CGFloat) {
        self.flashes = flashes
        self.cornerRadius = cornerRadius
    }

    public func makeNSView(context _: Context) -> NSView {
        FlashFillNSView(cornerRadius: cornerRadius)
    }

    public func updateNSView(_ view: NSView, context: Context) {
        (view as! FlashFillNSView)
            .show(
                flashes: flashes,
                color: NSColor(
                    context.environment.accentChoice.color(
                        in: context.environment.colorScheme
                    )
                )
                .cgColor
            )
    }
}

/// The fill itself: a layer with only a color and a corner radius, whose fade
/// the render server plays, so the app lays out nothing for each frame. A
/// click passes through it to the row.
private final class FlashFillNSView: NSView {
    private static let fadeKey = "fade"

    private let fill: CALayer = StillLayer.make()
    private var shownFlashes = 0
    /// Whether a flash waits for the view to stand in a window, where an
    /// animation runs.
    private var flashWaits = false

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

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        flashIfWaiting()
    }

    func show(flashes: Int, color: CGColor) {
        fill.backgroundColor = color
        guard flashes != shownFlashes else { return }
        shownFlashes = flashes
        flashWaits = true
        flashIfWaiting()
    }

    private func flashIfWaiting() {
        guard flashWaits, window != nil else { return }
        flashWaits = false
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = ThemeOpacity.tintStrong
        fade.toValue = 0
        fade.duration = 3
        fade.timingFunction = CAMediaTimingFunction(name: .easeOut)
        fill.add(fade, forKey: Self.fadeKey)
    }
}
