import AppKit
import BaeKit
import BaeKitStore
import OSLog

private let seekSliderLogger = Logger.bae("SeekSlider")

/// The seek bar's slim track, which shows its fill through Core Animation
/// layers (`ProgressTrackLayers`) and follows the pointer itself. A new value
/// changes the fill layer's width, and nothing draws again. It is no
/// `NSSlider`: `NSSliderCell` opens an `NSAnimationContext` group each time
/// it places its bar, and inside a SwiftUI window that group makes SwiftUI
/// apply its pending updates. Used by `SeekBarNSView`.
///
/// The value runs from 0 to 1: the fill the bar is given stands or runs
/// along the playback line, or the person presses or drags to a new one. A press jumps to the pointer, and
/// `mouseDown` follows the pointer until the release, so `isDragging` is
/// accurate. The control sends its action when the press starts and on each
/// move that changes the value, then reports the released value through
/// `onSeekComplete`.
final class SeekSlider: NSControl {
    /// The drawn track's thickness.
    private static let trackHeight: CGFloat = 5
    /// The height the control takes, taller than the track so a press near
    /// the track seeks; the height an `NSSlider` takes.
    private static let height: CGFloat = 16
    /// How far one VoiceOver increment or decrement seeks, in percent.
    private static let accessibilityStep = 5.0

    var accent: NSColor {
        didSet { needsDisplay = true }
    }

    /// Show `held` as the parts of the track whose bytes are here: the end of
    /// a part that grows glides when the parts were pushed.
    func show(held: [BridgeTrackSpan], arrival: FastValueArrival) {
        bar.show(spans: held, arrival: arrival)
    }

    /// How the fill moves. A press or drag makes it stand under the pointer.
    var fill: BarFill = .stands(0) {
        didSet { bar.show(fill) }
    }

    /// The fraction the track is filled to now, 0 to 1.
    var value: Double { fill.share(at: clock.mediaTime) }

    let bar = ProgressTrackLayers()
    private let clock: any LineClock

    var onSeekComplete: ((Double) -> Void)?
    private(set) var isDragging = false

    init(accent: NSColor, clock: any LineClock) {
        self.accent = accent
        self.clock = clock
        super.init(frame: .zero)
        wantsLayer = true
        layer?.addSublayer(bar.track)
        bar.show(fill)
        setContentHuggingPriority(.defaultHigh, for: .vertical)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override var intrinsicContentSize: NSSize {
        NSSize(width: NSView.noIntrinsicMetric, height: Self.height)
    }

    /// A press in a window that is not key seeks at once, as a player's seek
    /// bar does.
    override func acceptsFirstMouse(for _: NSEvent?) -> Bool { true }

    /// The drawn track, as wide as the control and centred in it.
    var trackRect: NSRect {
        NSRect(
            x: bounds.minX,
            y: bounds.midY - Self.trackHeight / 2,
            width: bounds.width,
            height: Self.trackHeight
        )
    }

    override var wantsUpdateLayer: Bool { true }

    /// Colors the layers; runs when the accent or the appearance changes,
    /// never for a new value.
    override func updateLayer() {
        bar.applyColors(
            accent: accent,
            spanColor: accent.withAlphaComponent(
                CGFloat(ThemeOpacity.tintStrong)
            ),
            appearance: effectiveAppearance
        )
    }

    override func layout() {
        super.layout()
        bar.place(in: trackRect)
    }

    /// A view back in a window places its fill again, with its animation.
    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        needsLayout = true
    }

    // MARK: - Pointer

    override func mouseDown(with event: NSEvent) {
        let track = trackRect
        guard isEnabled, track.width > 0 else { return }
        var pressed = true
        isDragging = true
        defer { isDragging = false }
        trackHorizontalPointer(from: event, in: track) { fraction, released in
            if pressed || fraction != value {
                fill = .stands(fraction)
                sendAction(action, to: target)
            }
            pressed = false
            if released {
                isDragging = false
                onSeekComplete?(value)
            }
        }
    }

    // MARK: - Accessibility

    override func isAccessibilityElement() -> Bool { true }

    override func accessibilityRole() -> NSAccessibility.Role? { .slider }

    /// The control is taller than the track so a press near the track seeks;
    /// its accessibility frame is the track the board draws.
    override func accessibilityFrame() -> NSRect {
        guard let window else {
            seekSliderLogger.debug("No accessibility frame: no window")
            return super.accessibilityFrame()
        }
        return window.convertToScreen(convert(trackRect, to: nil))
    }

    /// Screen readers read the position as a whole percent, 0 to 100, as a
    /// player's seek slider says it.
    override func accessibilityValue() -> Any? {
        Int(AccessibilityPercentage.percent(for: value))
    }

    override func accessibilityMinValue() -> Any? {
        AccessibilityPercentage.range.lowerBound
    }

    override func accessibilityMaxValue() -> Any? {
        AccessibilityPercentage.range.upperBound
    }

    override func setAccessibilityValue(_ value: Any?) {
        guard let percent = (value as? NSNumber)?.doubleValue else {
            seekSliderLogger.error(
                "Ignored a position that is no number: \(String(describing: value))"
            )
            return
        }
        seek(toPercent: percent)
    }

    override func accessibilityPerformIncrement() -> Bool {
        seek(
            toPercent: AccessibilityPercentage.percent(for: value)
                + Self.accessibilityStep
        )
    }

    override func accessibilityPerformDecrement() -> Bool {
        seek(
            toPercent: AccessibilityPercentage.percent(for: value)
                - Self.accessibilityStep
        )
    }

    /// Seek to `percent` of the track, as a release there would.
    @discardableResult
    private func seek(toPercent percent: Double) -> Bool {
        guard isEnabled else {
            seekSliderLogger.debug("Ignored a seek of the disabled slider")
            return false
        }
        fill = .stands(AccessibilityPercentage.fraction(for: percent))
        onSeekComplete?(value)
        return true
    }

    /// This slider's current value mapped to a position within `durationMs`,
    /// clamped to the track. Drives the live seek-shot label during a drag;
    /// the actual seek sends the raw ratio to core via `onSeekComplete`.
    func positionMs(forDuration durationMs: UInt64) -> UInt64 {
        UInt64(max(0, min(1, value)) * Double(durationMs))
    }
}

extension NSControl {
    /// Reports the fraction under the pointer on press, movement and release.
    public func trackHorizontalPointer(
        from press: NSEvent,
        in track: NSRect,
        _ report: (_ fraction: Double, _ released: Bool) -> Void
    ) {
        func fraction(at event: NSEvent) -> Double {
            let point = convert(event.locationInWindow, from: nil)
            return max(0, min(1, Double((point.x - track.minX) / track.width)))
        }

        report(fraction(at: press), false)
        while let event = NSApp.nextEvent(
            matching: [.leftMouseDragged, .leftMouseUp],
            until: .distantFuture,
            inMode: .eventTracking,
            dequeue: true
        ) {
            let released = event.type == .leftMouseUp
            report(fraction(at: event), released)
            if released { return }
        }
    }
}
