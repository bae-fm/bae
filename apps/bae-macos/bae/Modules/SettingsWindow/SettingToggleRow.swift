import BaeKit
import BaeKitViews
import SwiftUI

/// A settings switch whose explanation is the row's second line.
struct SettingToggleRow: View {
    @CountsBody(SettingToggleRow.self)
    private var countsBody

    @State
    private var action = LatestActionSlot<@MainActor (Bool) -> Void>()

    let title: LocalizedStringKey
    let note: LocalizedStringKey?
    let isOn: Bool
    /// Takes the value the person turns the switch to.
    let set: @MainActor (Bool) -> Void
    /// Whether the switch can be moved.
    let canChange: Bool

    init(
        title: LocalizedStringKey,
        note: LocalizedStringKey? = nil,
        isOn: Bool,
        set: @escaping @MainActor (Bool) -> Void,
        canChange: Bool = true
    ) {
        self.title = title
        self.note = note
        self.isOn = isOn
        self.set = set
        self.canChange = canChange
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow(title) {
            MacSwitch(title, isOn: isOn, set: action.keep(set))
                .disabled(!canChange)
        }
        .note(note.map { Text($0) })
    }
}
