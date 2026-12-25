import BaeKitViews
import SwiftUI

/// A group of radio rows, one for each of `values`, with `selected` checked.
/// A row's click, its VoiceOver press and the arrow keys choose its value.
public struct MacRadioRows<Value: Hashable>: View {
    @CountsBody(MacRadioRows.self)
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

    let values: [Value]
    let selected: Value
    let choose: (Value) -> Void
    let words: (Value) -> Words

    private var keyboard = ChoiceKeyboard<Value>()

    public init(
        _ values: [Value],
        selected: Value,
        choose: @escaping (Value) -> Void,
        words: @escaping (Value) -> Words
    ) {
        self.values = values
        self.selected = selected
        self.choose = choose
        self.words = words
    }

    public var body: some View {
        ForEach(values, id: \.self) { value in
            let row = words(value)
            MacRadioRow(
                title: row.title,
                note: row.note,
                accessibilityLabel: row.accessibilityLabel,
                checked: value == selected
            ) {
                choose(value)
            }
            .choiceKeys(
                value,
                of: values,
                selected: selected,
                keyboard: keyboard,
                choose: choose
            )
        }
        .countsLayout(countsBody)
    }
}
