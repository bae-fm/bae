import BaeKit
import BaeKitViews
import IosComponents
import SwiftUI

/// The screen of a setting with a fixed list of values, titled with the
/// setting's name: each value as a row that chooses it, the chosen one
/// checked, and the setting's `note` under the list. A tap writes the value,
/// and the screen stays open with the new value checked, as iOS's own
/// settings do.
public struct SettingsChoiceScreen<Choice: Hashable>: View {
    @CountsBody(SettingsChoiceScreen.self)
    private var countsBody

    let title: Text
    let back: Text
    let choices: [Choice]
    let chosen: Choice
    var note: Text?
    let words: (Choice) -> Text
    let choose: (Choice) -> Void

    public init(
        title: Text,
        back: Text,
        choices: [Choice],
        chosen: Choice,
        note: Text? = nil,
        words: @escaping (Choice) -> Text,
        choose: @escaping (Choice) -> Void
    ) {
        self.title = title
        self.back = back
        self.choices = choices
        self.chosen = chosen
        self.note = note
        self.words = words
        self.choose = choose
    }

    public var body: some View {
        IosScreen(title, back: back) {
            ScrollView {
                SettingsChoiceSection(
                    choices: choices,
                    chosen: chosen,
                    note: note,
                    words: words,
                    choose: choose
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// A section of a setting's values, each a row that chooses it with the chosen
/// one checked, under `title` when it has one, and the setting's `note` under
/// the list. Choosing the value already chosen writes nothing. A page that
/// shows the choices among its other sections uses it directly.
struct SettingsChoiceSection<Choice: Hashable>: View {
    @CountsBody(SettingsChoiceSection.self)
    private var countsBody

    var title: Text?
    let choices: [Choice]
    let chosen: Choice
    var note: Text?
    let words: (Choice) -> Text
    let choose: (Choice) -> Void

    var body: some View {
        IosSection(title, note: note) {
            IosList {
                ForEach(choices, id: \.self) { choice in
                    IosRow(
                        words(choice),
                        press: .chooses(isChosen: choice == chosen) {
                            guard choice != chosen else { return }
                            choose(choice)
                        }
                    )
                }
            }
        }
        .countsLayout(countsBody)
    }
}
