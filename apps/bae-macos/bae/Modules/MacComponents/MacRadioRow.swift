import BaeKit
import BaeKitViews
import SwiftUI

/// One choice of a group drawn as a row: a button round the radio in
/// its row, as the board draws it, and one radio button for VoiceOver over it
/// that reads the words' `accessibilityLabel`, is selected when `checked` and
/// makes the choice when pressed.
public struct MacRadioRow: View {
    @CountsBody(MacRadioRow.self)
    private var countsBody

    /// What a row says.
    public struct Words {
        let title: Text
        let note: Text?
        let accessibilityLabel: String

        public init(
            title: Text,
            note: Text? = nil,
            accessibilityLabel: String
        ) {
            self.title = title
            self.note = note
            self.accessibilityLabel = accessibilityLabel
        }
    }

    let words: Words
    let checked: Bool
    let choose: () -> Void

    public init(
        words: Words,
        checked: Bool,
        choose: @escaping () -> Void
    ) {
        self.words = words
        self.checked = checked
        self.choose = choose
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        Button {
            choose()
        } label: {
            MacRadio(title: words.title, note: words.note, checked: checked)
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
                label: words.accessibilityLabel,
                selected: checked,
                onPress: choose
            )
        }
        .containerValue(\.placesItselfInRow, true)
    }
}
