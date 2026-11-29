import BaeKit
import SwiftUI

/// The screen of a setting with a fixed list of values, titled with the
/// setting's name: each value as a row that chooses it, the chosen one
/// checked, and the setting's `note` under the list. A tap writes the value,
/// and the screen stays open with the new value checked, as iOS's own
/// settings do.
struct SettingsChoiceScreen<Choice: Hashable>: View {
    let title: Text
    let back: Text
    let choices: [Choice]
    let chosen: Choice
    var note: Text?
    let words: (Choice) -> Text
    let choose: (Choice) -> Void

    var body: some View {
        IosScreen(title, back: back) {
            ScrollView {
                IosSection(note: note) {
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
            }
        }
    }
}
