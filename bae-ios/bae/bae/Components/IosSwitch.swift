import BaeKit
import SwiftUI

/// A switch at the end of an `IosRow`, for a setting that is on or off: on in
/// the accent. `label` names it to VoiceOver, since the row draws the words.
/// `off` dims it while it can't change.
struct IosSwitch: View {
    private let label: Text
    @Binding
    private var isOn: Bool
    private let isOff: Bool

    init(_ label: Text, isOn: Binding<Bool>, off: Bool = false) {
        self.label = label
        self._isOn = isOn
        self.isOff = off
    }

    var body: some View {
        Toggle(isOn: $isOn) { label }
            .labelsHidden()
            .toggleStyle(IosSwitchStyle())
            .disabled(isOff)
            .opacity(isOff ? ThemeOpacity.off : 1)
    }
}

/// The design system's switch: a 51 by 31 track in the tile colour, filled
/// with the chosen accent while on, and a white knob 27 across that slides to
/// the end that is on. The system's switch draws at another size, in the
/// system's green or the tint, so bae draws its own. VoiceOver reads the
/// system switch.
private struct IosSwitchStyle: ToggleStyle {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.isEnabled)
    private var isEnabled

    private static let width: CGFloat = 51
    private static let height: CGFloat = 31
    private static let inset: CGFloat = 2
    /// The board's knob shadow is 0 2px 4px.
    private static let shadowBlur: CGFloat = 4
    private static let shadowOffset: CGFloat = 2

    func makeBody(configuration: Configuration) -> some View {
        let knob = Self.height - Self.inset * 2
        return Capsule()
            .fill(
                configuration.isOn
                    ? AnyShapeStyle(accent.fillColor)
                    : AnyShapeStyle(Theme.tile)
            )
            .overlay(alignment: configuration.isOn ? .trailing : .leading) {
                ShadowedFace(
                    cornerRadius: knob / 2,
                    blur: Self.shadowBlur,
                    offset: Self.shadowOffset,
                    fill: AnyShapeStyle(Theme.onFill)
                )
                .frame(width: knob, height: knob)
                .padding(Self.inset)
            }
            .frame(width: Self.width, height: Self.height)
            .animation(.snappy, value: configuration.isOn)
            .contentShape(Capsule())
            .onTapGesture {
                guard isEnabled else { return }
                configuration.isOn = !configuration.isOn
            }
            .accessibilityRepresentation {
                Toggle(configuration).toggleStyle(.switch)
            }
    }
}
