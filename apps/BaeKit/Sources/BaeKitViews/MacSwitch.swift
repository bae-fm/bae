import BaeKit
import SwiftUI

/// A switch. `title` names it to VoiceOver; the row it sits in draws the
/// words, so the switch draws none of its own.
public struct MacSwitch: View {
    @CountsBody(MacSwitch.self)
    private var countsBody

    private let title: LocalizedStringKey
    private let isOn: Bool
    private let set: LatestAction<@MainActor (Bool) -> Void>

    /// `set` takes the value the person turns the switch to. The switch holds
    /// the value and not a binding, and a `LatestAction` and not a closure,
    /// because SwiftUI counts a closure, or a binding made of closures, as
    /// changed on each update and runs the body again.
    public init(
        _ title: LocalizedStringKey,
        isOn: Bool,
        set: LatestAction<@MainActor (Bool) -> Void>
    ) {
        self.title = title
        self.isOn = isOn
        self.set = set
    }

    public var body: some View {
        Toggle(
            title,
            isOn: Binding(get: { isOn }, set: { set.run($0) })
        )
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
