import AppKit
import BaeKit
import BaeKitServices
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
                muteButton(settings)

                VolumeSliderTrack(
                    value: settings.volume,
                    onDrag: onDrag,
                    onChange: onChange
                )
                .frame(width: Self.sliderWidth)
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
    let onChange: (Float) async -> Void

    /// The level under the pointer, from the gesture's start until the call that sets it returns.
    @State
    private var dragValue: Float?

    /// The track's thickness.
    private static let trackHeight: CGFloat = 5

    /// The height of the area that takes a click or drag.
    private static let targetHeight: CGFloat = 20

    private var clamped: Float { max(0, min(1, dragValue ?? value)) }

    /// Show `level` and set it through `onChange`, until that set returns.
    private func set(_ level: Float) {
        dragValue = level
        Task {
            await onChange(level)
            // When a new drag started while this call ran, keep that drag's level.
            if dragValue == level {
                dragValue = nil
            }
        }
    }

    var body: some View {
        GeometryReader { geo in
            let width = geo.size.width
            ZStack(alignment: .leading) {
                Capsule()
                    .fill(Theme.hairline)
                Capsule()
                    .fill(Theme.accent)
                    .frame(width: CGFloat(clamped) * width)
            }
            .frame(width: width, height: Self.trackHeight)
            .accessibilityHidden(true)
        }
        .frame(height: Self.trackHeight)
        .overlay {
            VolumeSliderInput(
                percent: AccessibilityPercentage.percent(for: Double(clamped)),
                trackHeight: Self.trackHeight,
                move: { level in
                    dragValue = level
                    onDrag(level)
                },
                set: { set($0) }
            )
            .frame(height: Self.targetHeight)
        }
        .countsLayout(countsBody)
    }
}

/// Handles the slider's pointer tracking and accessibility input. AppKit's
/// tracking loop consumes the drag and release before handing layout back
/// to the window. The accessible frame matches the track's drawn height.
struct VolumeSliderInput: NSViewRepresentable {
    let percent: Double
    let trackHeight: CGFloat
    let move: (Float) -> Void
    let set: (Float) -> Void

    func makeNSView(context _: Context) -> Control {
        Control()
    }

    func updateNSView(_ view: Control, context _: Context) {
        view.percent = percent
        view.trackHeight = trackHeight
        view.move = move
        view.set = set
    }

    final class Control: NSControl {
        var percent: Double = 0
        var trackHeight: CGFloat = 0
        var move: (Float) -> Void = { _ in }
        var set: (Float) -> Void = { _ in }

        private static let step = 5.0

        override func mouseDown(with event: NSEvent) {
            guard isEnabled, bounds.width > 0 else { return }
            var level = self.level(at: event)
            move(level)
            while let next = NSApp.nextEvent(
                matching: [.leftMouseDragged, .leftMouseUp],
                until: .distantFuture,
                inMode: .eventTracking,
                dequeue: true
            ) {
                let moved = self.level(at: next)
                if next.type == .leftMouseUp {
                    set(moved)
                    return
                }
                if moved != level {
                    level = moved
                    move(level)
                }
            }
        }

        private func level(at event: NSEvent) -> Float {
            let point = convert(event.locationInWindow, from: nil)
            let relative = (point.x - bounds.minX) / bounds.width
            return Float(max(0, min(1, relative)))
        }

        override func accessibilityFrame() -> NSRect {
            guard let window else { return super.accessibilityFrame() }
            let track = NSRect(
                x: bounds.minX,
                y: bounds.midY - trackHeight / 2,
                width: bounds.width,
                height: trackHeight
            )
            return window.convertToScreen(convert(track, to: nil))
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
            set(Float(AccessibilityPercentage.fraction(for: value)))
        }
        override func accessibilityPerformIncrement() -> Bool {
            set(
                Float(
                    AccessibilityPercentage.fraction(for: percent + Self.step)
                )
            )
            return true
        }
        override func accessibilityPerformDecrement() -> Bool {
            set(
                Float(
                    AccessibilityPercentage.fraction(for: percent - Self.step)
                )
            )
            return true
        }
    }
}
