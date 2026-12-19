import AppKit
import BaeKit
import Combine
import SwiftUI

/// The accent fill that flashes over a row a jump arrives at: it shows at the
/// strong tint and fades out over three seconds, again from each flash.
public struct FlashFill: NSViewRepresentable {
    /// Sends once for each flash the row has.
    private let flashes: AnyPublisher<Void, Never>
    private let cornerRadius: CGFloat

    public init(flashes: AnyPublisher<Void, Never>, cornerRadius: CGFloat) {
        self.flashes = flashes
        self.cornerRadius = cornerRadius
    }

    public func makeNSView(context _: Context) -> NSView {
        let view = FlashFillNSView(cornerRadius: cornerRadius)
        view.listen(to: flashes)
        return view
    }

    public func updateNSView(_ view: NSView, context: Context) {
        guard let fill = view as? FlashFillNSView else {
            preconditionFailure("FlashFill makes only FlashFillNSView")
        }
        fill.show(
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
    private var subscription: AnyCancellable?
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

    func listen(to flashes: AnyPublisher<Void, Never>) {
        subscription = flashes.sink { [weak self] in
            self?.flashWaits = true
            self?.flashIfWaiting()
        }
    }

    func show(color: CGColor) {
        fill.backgroundColor = color
    }

    private func flashIfWaiting() {
        guard flashWaits, window != nil else { return }
        flashWaits = false
        let fade = CABasicAnimation(keyPath: "opacity")
        fade.fromValue = ThemeOpacity.tintStrong
        fade.toValue = 0
        fade.duration = 3
        fade.timingFunction = CAMediaTimingFunction(name: .easeOut)
        // The fill already stands at no opacity, and the fade's end does no
        // work, so nothing waits for it.
        UnwaitedMotion.mark(fade)
        fill.add(fade, forKey: Self.fadeKey)
    }
}
