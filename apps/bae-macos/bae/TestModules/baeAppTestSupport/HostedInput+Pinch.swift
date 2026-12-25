import AppKit
import Testing

extension HostedInput {
    /// A pinch that magnifies what is under `point`, in `window`'s
    /// coordinates, by `amount`: 1 doubles it.
    static func pinch(
        by amount: CGFloat,
        at point: NSPoint,
        in window: NSWindow
    ) throws {
        let frameView = try #require(window.contentView?.superview)
        let responder = try #require(frameView.hitTest(point))
        let steps: [(NSEvent.Phase, CGFloat)] = [
            (.began, 0), (.changed, amount), (.ended, 0),
        ]
        for (step, (phase, magnification)) in steps.enumerated() {
            responder.magnify(
                with: MagnificationEvent(
                    phase: phase,
                    amount: magnification,
                    location: point,
                    window: window,
                    timestamp: TimeInterval(step + 1)
                )
            )
        }
    }
}

// AppKit delivers a pinch to the view under the gesture through magnify(with:).
// NSEvent does not expose a factory for a magnification gesture.
private final class MagnificationEvent: NSEvent, @unchecked Sendable {
    private let gesturePhase: Phase
    private let amount: CGFloat
    private let location: NSPoint
    private let target: NSWindow
    private let time: TimeInterval

    init(
        phase: Phase,
        amount: CGFloat,
        location: NSPoint,
        window: NSWindow,
        timestamp: TimeInterval
    ) {
        time = timestamp
        gesturePhase = phase
        self.amount = amount
        self.location = location
        target = window
        super.init()
    }

    required init?(coder: NSCoder) { return nil }

    override var type: EventType { .magnify }
    override var phase: Phase { gesturePhase }
    override var magnification: CGFloat { amount }
    override var locationInWindow: NSPoint { location }
    override var window: NSWindow? { target }
    override var timestamp: TimeInterval { time }
    override var modifierFlags: ModifierFlags { [] }
}
