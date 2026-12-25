import BaeKitViews
import SwiftUI

/// A group of radio rows, one for each of `choices`, with the one whose value
/// is `selected` checked. A row's click, its VoiceOver press and the arrow keys
/// choose its value.
public struct MacRadioRows<Value: Hashable>: View {
    @CountsBody(MacRadioRows.self)
    private var countsBody

    /// One row: the value it chooses and what it says.
    public struct Choice {
        let value: Value
        let words: MacRadioRow.Words

        public init(_ value: Value, _ words: MacRadioRow.Words) {
            self.value = value
            self.words = words
        }
    }

    let choices: [Choice]
    let selected: Value
    let choose: (Value) -> Void

    private var keyboard = ChoiceKeyboard<Value>()

    public init(
        _ choices: [Choice],
        selected: Value,
        choose: @escaping (Value) -> Void
    ) {
        self.choices = choices
        self.selected = selected
        self.choose = choose
    }

    public var body: some View {
        let values = choices.map(\.value)
        ForEach(Array(values.enumerated()), id: \.element) { place, value in
            MacRadioRow(
                words: choices[place].words,
                checked: value == selected
            ) {
                choose(value)
            }
            .choiceKeys(
                at: place,
                of: values,
                selected: selected,
                keyboard: keyboard,
                choose: { choose(values[$0]) }
            )
        }
        .countsLayout(countsBody)
    }
}
