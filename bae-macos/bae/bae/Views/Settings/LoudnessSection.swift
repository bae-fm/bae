import BaeKit
import SwiftUI

/// Loudness, under the pause and restore settings: Off, Per track and Per
/// album as radio buttons, each with a line that says what it does. The
/// config mirror moves the checked radio once a write lands, so a refused
/// write leaves it where it was.
struct LoudnessSection: View {
    let configStore: ConfigStore
    let setLoudness: @Sendable (BridgeLoudness) async throws -> Void
    /// Takes the error, not a rendered line, like the other Playback
    /// settings.
    let showError: @MainActor (any Error) -> Void

    var body: some View {
        MacSection("Loudness") {
            ForEach(Self.choices, id: \.loudness) { choice in
                Button {
                    choose(choice.loudness)
                } label: {
                    MacRadio(
                        title: choice.title,
                        note: choice.note,
                        checked: configStore.config.loudness == choice.loudness
                    )
                    .placedInRow(RowMetrics.placement)
                }
                .buttonStyle(.accentPlain)
                // The row is one radio button as tall and wide as the row, as
                // the board draws it, and says so to VoiceOver.
                .accessibilityHidden(true)
                .overlay {
                    MacRadioAccessibility(
                        label: choice.accessibilityLabel,
                        selected: configStore.config.loudness == choice.loudness
                    ) {
                        choose(choice.loudness)
                    }
                }
                .containerValue(\.placesItselfInRow, true)
            }
        }
    }

    private func choose(_ loudness: BridgeLoudness) {
        Task {
            do {
                try await setLoudness(loudness)
            }
            catch {
                showError(error)
            }
        }
    }

    /// One radio of the section: the choice, its name and the line under it.
    struct Choice {
        let loudness: BridgeLoudness
        let title: Text
        let note: Text
        let accessibilityLabel: String
    }

    /// Every choice, in the order the board draws them.
    static let choices: [Choice] = [
        Choice(
            loudness: .off,
            title: Text("Off"),
            note: Text("Plays every file as it is."),
            accessibilityLabel: String(localized: "Off")
                + " " + String(localized: "Plays every file as it is.")
        ),
        Choice(
            loudness: .track,
            title: Text("Per track"),
            note: Text(
                "Evens out every track; use it for shuffle and playlists."
            ),
            accessibilityLabel: String(localized: "Per track")
                + " "
                + String(
                    localized:
                        "Evens out every track; use it for shuffle and playlists."
                )
        ),
        Choice(
            loudness: .album,
            title: Text("Per album"),
            note: Text(
                "Keeps an album’s quiet and loud songs as the artist set them and evens out one album against another."
            ),
            accessibilityLabel: String(localized: "Per album")
                + " "
                + String(
                    localized:
                        "Keeps an album’s quiet and loud songs as the artist set them and evens out one album against another."
                )
        ),
    ]
}
