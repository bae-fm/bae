import BaeKit
import SwiftUI

/// The design system's switch, which `MacSwitch` and the iOS app's
/// `IosSwitch` draw at their platform's size: a track in the tile colour,
/// filled with the chosen accent's swatch colour while on, and a white knob
/// that slides to the end that is on. The system's switch draws in the
/// system's accent or green, at its own size, whichever accent the person
/// chose, so bae draws its own. The keyboard takes it as a button: while the
/// system's setting puts buttons in Tab's order, Tab reaches it, Space turns
/// it and it wears the accent's focus ring. VoiceOver reads the system switch.
public struct SwitchStyle: ToggleStyle {
    /// A platform's switch: its track's size, the knob's inset in it, the
    /// knob's shadow as the board's `box-shadow` gives it, and how far a
    /// switch that can't change dims.
    public struct Metrics: Sendable {
        let width: CGFloat
        let height: CGFloat
        let inset: CGFloat
        let shadowBlur: CGFloat
        let shadowOffset: CGFloat
        let disabledOpacity: Double

        public init(
            width: CGFloat,
            height: CGFloat,
            inset: CGFloat,
            shadowBlur: CGFloat,
            shadowOffset: CGFloat,
            disabledOpacity: Double
        ) {
            self.width = width
            self.height = height
            self.inset = inset
            self.shadowBlur = shadowBlur
            self.shadowOffset = shadowOffset
            self.disabledOpacity = disabledOpacity
        }
    }

    private let metrics: Metrics

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.isEnabled)
    private var isEnabled

    public init(_ metrics: Metrics) {
        self.metrics = metrics
    }

    public func makeBody(configuration: Configuration) -> some View {
        let knob = metrics.height - metrics.inset * 2
        return Button {
            configuration.isOn = !configuration.isOn
        } label: {
            Capsule()
                .fill(
                    configuration.isOn
                        ? AnyShapeStyle(accent.fillColor)
                        : AnyShapeStyle(Theme.tile)
                )
                .overlay(
                    alignment: configuration.isOn ? .trailing : .leading
                ) {
                    ShadowedFace(
                        cornerRadius: knob / 2,
                        blur: metrics.shadowBlur,
                        offset: metrics.shadowOffset,
                        fill: AnyShapeStyle(Theme.onFill)
                    )
                    .frame(width: knob, height: knob)
                    .padding(metrics.inset)
                }
                .frame(width: metrics.width, height: metrics.height)
                .compositingGroup()
                .opacity(isEnabled ? 1 : metrics.disabledOpacity)
                .contentShape(Capsule())
        }
        .buttonStyle(
            TrackLook().accentFocus(cornerRadius: metrics.height / 2)
        )
        .accessibilityRepresentation {
            Toggle(configuration).toggleStyle(.switch)
        }
    }

    /// The track as it is drawn: a press changes nothing, and the track dims
    /// itself while the switch can't change.
    private struct TrackLook: ButtonStyle {
        func makeBody(configuration: Configuration) -> some View {
            configuration.label
        }
    }
}
