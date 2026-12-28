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
    private let isOn: Bool
    private let set: LatestAction<@MainActor (Bool) -> Void>
    private let isOff: Bool

    /// `set` takes the value the person turns the switch to. The switch holds
    /// the value and not a binding, and a `LatestAction` and not a closure,
    /// because SwiftUI counts a closure, or a binding, as changed when it
    /// updates the view, as a question opening or closing makes it do, and
    /// runs the body again.
    public init(
        _ label: Text,
        isOn: Bool,
        set: LatestAction<@MainActor (Bool) -> Void>,
        off: Bool = false
    ) {
        self.label = label
        self.isOn = isOn
        self.set = set
        self.isOff = off
    }

    public var body: some View {
        Toggle(isOn: Binding(get: { isOn }, set: { set.run($0) })) { label }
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
