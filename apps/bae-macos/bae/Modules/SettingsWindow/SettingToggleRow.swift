import BaeKit
import BaeKitViews
import SwiftUI

/// A settings switch whose explanation is the row's second line, with room
/// after the title for a help button.
struct SettingToggleRow<Help: View>: View {
    @CountsBody(SettingToggleRow.self)
    private var countsBody

    @State
    private var action = LatestActionSlot<@MainActor (Bool) -> Void>()

    let title: LocalizedStringKey
    let note: LocalizedStringKey?
    let isOn: Bool
    /// Takes the value the person turns the switch to.
    let set: @MainActor (Bool) -> Void
    /// Whether the switch can be moved; the help beside it stays usable.
    let canChange: Bool
    @ViewBuilder
    let help: Help

    init(
        title: LocalizedStringKey,
        note: LocalizedStringKey? = nil,
        isOn: Bool,
        set: @escaping @MainActor (Bool) -> Void,
        canChange: Bool = true,
        @ViewBuilder help: () -> Help = { EmptyView() }
    ) {
        self.title = title
        self.note = note
        self.isOn = isOn
        self.set = set
        self.canChange = canChange
        self.help = help()
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow(title) {
            MacSwitch(title, isOn: isOn, set: action.keep(set))
                .disabled(!canChange)
        }
        .note(note.map { Text($0) })
        .info { help }
    }
}
