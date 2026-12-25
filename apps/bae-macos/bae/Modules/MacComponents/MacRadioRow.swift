import BaeKit
import BaeKitViews
import SwiftUI

/// One choice of a group drawn as a row: a button round the radio in
/// its row, as the board draws it, and one radio button for VoiceOver over it
/// that reads `accessibilityLabel`, is selected when `checked` and makes the
/// choice when pressed.
public struct MacRadioRow: View {
    @CountsBody(MacRadioRow.self)
    private var countsBody

    let title: Text
    var note: Text?
    let accessibilityLabel: String
    let checked: Bool
    let choose: () -> Void

    public init(
        title: Text,
        note: Text? = nil,
        accessibilityLabel: String,
        checked: Bool,
        choose: @escaping () -> Void
    ) {
        self.title = title
        self.note = note
        self.accessibilityLabel = accessibilityLabel
        self.checked = checked
        self.choose = choose
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        Button {
            choose()
        } label: {
            MacRadio(title: title, note: note, checked: checked)
                // The board's radio row starts its radio and name at the
                // top of the row, where other rows centre theirs.
                .placedInRow(RowMetrics.placement, alignment: .top)
        }
        .buttonStyle(PlainButtonLook())
        // Its group, `MacRadioRows`, gives a row the keyboard.
        .focusable(false)
        .accessibilityHidden(true)
        .overlay {
            MacRadioAccessibility(
                label: accessibilityLabel,
                selected: checked,
                onPress: choose
            )
        }
        .containerValue(\.placesItselfInRow, true)
    }
}
