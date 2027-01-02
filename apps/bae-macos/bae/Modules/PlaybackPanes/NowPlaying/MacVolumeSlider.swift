import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import OSLog
import SwiftUI

/// The volume at the end of the now playing bar: mute and a knobless slider,
/// or, while playback is on a receiver that takes no volume from bae, the line
/// that says where the volume is set. While core has not said the settings,
/// the controls keep their place and show nothing.
struct MacVolumeSlider: View {
    @CountsBody(MacVolumeSlider.self)
    private var countsBody

    /// What the volume offers.
    enum Controls: Equatable {
        /// The receiver playback is on keeps its own volume: a line names it
        /// in place of mute and the slider, which could only be refused.
        case setOnReceiver(String)
        case controls(PlaybackSettings)
        /// Core has not said the settings yet: the controls keep their place.
        case waitingForCore
    }

    let controls: Controls
    /// The level a drag is at: moves the output, stores nothing.
    let onDrag: (Float) -> Void
    /// A drag ended with no level to set.
    let onDragCancelled: () -> Void
    /// The level a drag or click ends on.
    let onChange: (Float) async -> Void
    /// Mute or unmute: the value the mute button sets.
    let onSetMuted: (Bool) -> Void

    private static let sliderWidth: CGFloat = 96

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            switch controls {
            case .setOnReceiver(let name):
                Text("Volume is set on \(name)")
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .lineLimit(1)
            case .controls(let settings):
                HStack(spacing: ThemeSpace.group) {
                    muteButton(settings)

                    VolumeSliderTrack(
                        value: settings.volume,
                        onDrag: onDrag,
                        onDragCancelled: onDragCancelled,
                        onChange: onChange
                    )
                    .frame(width: Self.sliderWidth)
                }
                .keepsPlaybackDirection()
            case .waitingForCore:
                MacTransport.controlSpace

                Color.clear.frame(width: Self.sliderWidth, height: 1)
            }
        }
        .countsLayout(countsBody)
    }

    private func muteButton(_ settings: PlaybackSettings) -> some View {
        let isMuted = settings.isMuted
        return MacIconButton(
            symbol: Self.muteIconName(settings),
            label: isMuted ? "Unmute" : "Mute"
        ) {
            onSetMuted(!isMuted)
        }
    }

    /// The speaker glyph for the volume: silenced when muted or at zero, one
    /// wave up to 0.55, two above it.
    private static func muteIconName(_ settings: PlaybackSettings) -> String {
        if settings.isMuted || settings.volume == 0 {
            return "speaker.slash.fill"
        }
        return settings.volume <= 0.55
            ? "speaker.wave.1.fill" : "speaker.wave.2.fill"
    }
}

private let volumeSliderLogger = Logger.bae("MacVolumeSlider")

/// A knobless volume slider. During a click or drag it shows the level under
/// the pointer and reports each one through `onDrag`. The slider sets the
/// level the gesture ends on once through `onChange` and shows that level
/// until the call returns, and then shows `value`.
private struct VolumeSliderTrack: View {
    @CountsBody(VolumeSliderTrack.self)
    private var countsBody

    let value: Float
    let onDrag: (Float) -> Void
    let onDragCancelled: () -> Void
    let onChange: (Float) async -> Void

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme

    var body: some View {
        Color.clear
            .accessibilityHidden(true)
            .frame(height: volumeTrackHeight)
            .overlay {
                VolumeSliderInput(
                    level: value,
                    accent: NSColor(accent.color(in: colorScheme)),
                    move: onDrag,
                    cancel: onDragCancelled,
                    set: onChange
                )
                .frame(height: 20)
            }
            .countsLayout(countsBody)
    }
}

private let volumeTrackHeight: CGFloat = 5

/// The native slider changes its fill layer and accessible value as the
/// pointer moves, and holds the dropped value until its write returns.
struct VolumeSliderInput: NSViewRepresentable {
    let level: Float
    let accent: NSColor
    let move: (Float) -> Void
    let cancel: () -> Void
    let set: (Float) async -> Void

    func makeNSView(context _: Context) -> Control {
        Control(frame: .zero)
    }

    func updateNSView(_ view: Control, context: Context) {
        view.commandCount = context.environment.commandCount
        view.apply(level: level, accent: accent)
        view.move = move
        view.cancel = cancel
        view.set = set
    }

    final class Control: NSControl {
        var move: (Float) -> Void = { _ in }
        var cancel: () -> Void = {}
        var set: (Float) async -> Void = { _ in }
        /// Where a release's write counts.
        var commandCount: UnansweredCount?

        private let bar = ProgressTrackLayers()
        private var accent = NSColor.clear
        private var storedLevel = 0.0
        private var shownLevel = 0.0
        private var gesture: Gesture?
        private var gestures = 0

        /// The change of the level under way, by its number.
        private enum Gesture: Equatable {
            case dragging(Int)
            /// The level it ended on is being stored.
            case storing(Int)
        }

        private static let step = 5.0

        override init(frame: NSRect) {
            super.init(frame: frame)
            wantsLayer = true
            layer?.addSublayer(bar.track)
            show(storedLevel)
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) { fatalError() }

        func apply(level: Float, accent: NSColor) {
            storedLevel = Double(level)
            if gesture == nil { show(storedLevel) }
            if self.accent != accent {
                self.accent = accent
                needsDisplay = true
            }
        }

        override var wantsUpdateLayer: Bool { true }

        override func updateLayer() {
            bar.applyColors(accent: accent, appearance: effectiveAppearance)
        }

        private var trackRect: NSRect {
            NSRect(
                x: bounds.minX,
                y: bounds.midY - volumeTrackHeight / 2,
                width: bounds.width,
                height: volumeTrackHeight
            )
        }

        override func layout() {
            super.layout()
            bar.place(in: trackRect)
        }

        override func mouseDown(with event: NSEvent) {
            let track = trackRect
            guard isEnabled, track.width > 0 else { return }
            let id = nextGesture()
            gesture = .dragging(id)
            var previous: Double?
            trackHorizontalPointer(from: event, in: track) { level, released in
                // The drag ended when the control left the window.
                guard gesture == .dragging(id) else { return }
                if released {
                    commit(level)
                }
                else if level != previous {
                    show(level)
                    move(Float(level))
                    previous = level
                }
            }
        }

        /// A control that leaves the window, as when playback moves to a
        /// receiver that takes no volume, ends its drag, so that nothing
        /// sends that receiver a level.
        override func viewWillMove(toWindow newWindow: NSWindow?) {
            super.viewWillMove(toWindow: newWindow)
            guard newWindow == nil else { return }
            if case .dragging = gesture { cancel() }
            gesture = nil
        }

        private func show(_ level: Double) {
            shownLevel = level
            bar.show(fraction: level)
        }

        private func nextGesture() -> Int {
            gestures += 1
            return gestures
        }

        private func commit(_ level: Double) {
            let id = nextGesture()
            gesture = .storing(id)
            show(level)
            let write = set
            UnansweredCommand.task(counting: commandCount) { [self] in
                await write(Float(level))
                guard gesture == .storing(id) else { return }
                gesture = nil
                show(storedLevel)
            }
        }

        private var percent: Double {
            AccessibilityPercentage.percent(for: shownLevel)
        }

        override func accessibilityFrame() -> NSRect {
            guard let window else { return super.accessibilityFrame() }
            return window.convertToScreen(convert(trackRect, to: nil))
        }

        override func isAccessibilityElement() -> Bool { true }
        override func accessibilityRole() -> NSAccessibility.Role? { .slider }
        override func accessibilityLabel() -> String? {
            String(localized: "Volume")
        }
        override func accessibilityValue() -> Any? { Int(percent) }
        override func accessibilityMinValue() -> Any? {
            AccessibilityPercentage.range.lowerBound
        }
        override func accessibilityMaxValue() -> Any? {
            AccessibilityPercentage.range.upperBound
        }
        override func setAccessibilityValue(_ value: Any?) {
            guard let value = (value as? NSNumber)?.doubleValue else {
                volumeSliderLogger.error(
                    "Ignored a volume that is no number: \(String(describing: value))"
                )
                return
            }
            commit(AccessibilityPercentage.fraction(for: value))
        }
        override func accessibilityPerformIncrement() -> Bool {
            commit(AccessibilityPercentage.fraction(for: percent + Self.step))
            return true
        }

        override func accessibilityPerformDecrement() -> Bool {
            commit(AccessibilityPercentage.fraction(for: percent - Self.step))
            return true
        }
    }
}
