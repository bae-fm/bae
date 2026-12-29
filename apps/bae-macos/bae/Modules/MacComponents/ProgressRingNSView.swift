import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews

/// The AppKit view of the progress ring: a stream hands it each new share, up
/// to four a second, and the render server glides its stroke there or turns
/// its arc, so no value runs a SwiftUI update. The arc holds still in a window
/// whose spinners do.
public final class ProgressRingNSView: NSView, SpinningView {
    private let ring = ProgressRingLayers()

    var color: NSColor {
        didSet { needsDisplay = true }
    }

    public init(color: NSColor) {
        self.color = color
        super.init(frame: .zero)
        wantsLayer = true
        layer?.addSublayer(ring.track)
        layer?.addSublayer(ring.fill)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// What VoiceOver calls the ring, which makes it an element of its own.
    var name: String? {
        didSet {
            setAccessibilityElement(name != nil)
            setAccessibilityLabel(name)
        }
    }

    /// The ring handles no mouse event: where one can be clicked, the button
    /// around it takes the click.
    public override func hitTest(_: NSPoint) -> NSView? { nil }

    public override func accessibilityRole() -> NSAccessibility.Role? {
        .progressIndicator
    }

    public override var wantsUpdateLayer: Bool { true }

    public override func updateLayer() {
        effectiveAppearance.performAsCurrentDrawingAppearance {
            ring.track.strokeColor = NSColor(Theme.hairline).cgColor
            ring.fill.strokeColor = color.cgColor
        }
    }

    public override func layout() {
        super.layout()
        ring.place(in: bounds)
    }

    /// AppKit drops a layer's animations as its view leaves its window, so
    /// the turn starts again as a window takes the view.
    public override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        syncAnimation()
        ring.restartTurn()
    }

    /// A child window is put under its parent after its content is in it, so
    /// the window that holds the view can change what it holds still before
    /// the view's first draw.
    public override func viewWillDraw() {
        super.viewWillDraw()
        syncAnimation()
    }

    public func syncAnimation() {
        ring.holdsStill = window?.holdsSpinnersStill ?? false
    }

    var reducesMotion: Bool {
        get { ring.reducesMotion }
        set { ring.reducesMotion = newValue }
    }

    /// Show `content`, following its stream when it has one.
    public func show(_ content: RingShare) {
        ring.show(content)
    }

    /// Show the share of a step that the caller follows; nil turns the arc.
    public func show(step share: Double?, arrival: FastValueArrival) {
        ring.show(step: share, arrival: arrival)
    }

    public func stopFollowing() {
        ring.stopFollowing()
    }
}
