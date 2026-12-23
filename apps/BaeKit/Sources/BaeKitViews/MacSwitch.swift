import BaeKit
import SwiftUI

/// What a `MacSwitch` runs when the person turns it. The view that shows the
/// switch keeps one in its state and hands the switch the same one on each run
/// of its body, so SwiftUI, which can't compare closures, has none to count as
/// a change to the switch.
@MainActor
public final class SwitchAction {
    /// The closure of the switch that was built last.
    fileprivate var set: (@MainActor (Bool) -> Void)?

    public init() {}

    fileprivate func turn(to isOn: Bool) {
        guard let set else {
            preconditionFailure("MacSwitch gives its action a closure")
        }
        set(isOn)
    }
}

/// A switch. `title` names it to VoiceOver; the row it sits in draws the
/// words, so the switch draws none of its own.
public struct MacSwitch: View {
    @CountsBody(MacSwitch.self)
    private var countsBody

    private let title: LocalizedStringKey
    private let isOn: Bool
    private let action: SwitchAction

    /// `set` takes the value the person turns the switch to, and `action`
    /// keeps the newest `set`. The switch holds the value and not a binding,
    /// and `action` and not `set`, because SwiftUI counts a closure, or a
    /// binding made of closures, as changed on each update and runs the body
    /// again.
    public init(
        _ title: LocalizedStringKey,
        isOn: Bool,
        action: SwitchAction,
        set: @escaping @MainActor (Bool) -> Void
    ) {
        action.set = set
        self.title = title
        self.isOn = isOn
        self.action = action
    }

    public var body: some View {
        Toggle(
            title,
            isOn: Binding(get: { isOn }, set: { action.turn(to: $0) })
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
