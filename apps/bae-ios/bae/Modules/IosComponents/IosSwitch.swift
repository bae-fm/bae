import BaeKit
import BaeKitViews
import SwiftUI

/// A switch at the end of an `IosRow`, for a setting that is on or off: on in
/// the accent. `label` names it to VoiceOver, since the row draws the words.
/// `off` dims it while it can't change.
public struct IosSwitch: View {
    @CountsBody(IosSwitch.self)
    private var countsBody

    private let label: Text
    @Binding
    private var isOn: Bool
    private let isOff: Bool

    public init(_ label: Text, isOn: Binding<Bool>, off: Bool = false) {
        self.label = label
        self._isOn = isOn
        self.isOff = off
    }

    public var body: some View {
        Toggle(isOn: $isOn) { label }
            .labelsHidden()
            .toggleStyle(SwitchStyle(Self.metrics))
            .countedAnimation(.snappy, value: isOn)
            .disabled(isOff)
            .countsLayout(countsBody)
    }

    /// A 51 by 31 track with a knob 27 across, as UIKit's switch draws it;
    /// the board's knob shadow is 0 2px 4px.
    private static let metrics = SwitchStyle.Metrics(
        width: 51,
        height: 31,
        inset: 2,
        shadowBlur: 4,
        shadowOffset: 2,
        disabledOpacity: ThemeOpacity.off
    )
}
