import BaeKit
import SwiftUI

/// A switch. `title` names it to VoiceOver; the row it sits in draws the
/// words, so the switch draws none of its own.
public struct MacSwitch: View {
    @CountsBody(MacSwitch.self)
    private var countsBody

    private let title: LocalizedStringKey
    @Binding
    private var isOn: Bool

    public init(_ title: LocalizedStringKey, isOn: Binding<Bool>) {
        self.title = title
        self._isOn = isOn
    }

    public var body: some View {
        Toggle(title, isOn: $isOn)
            .labelsHidden()
            .toggleStyle(SwitchStyle(Self.metrics))
            .countsLayout(countsBody)
    }

    /// A 32 by 18 track; the board's knob shadow is 0 1px 2px.
    private static let metrics = SwitchStyle.Metrics(
        width: 32,
        height: 18,
        inset: 2,
        shadowBlur: 2,
        shadowOffset: 1,
        disabledOpacity: 0.45
    )
}
