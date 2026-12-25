import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// Loudness, under the pause and restore settings: Off, Per track and Per
/// album as radio buttons, each with a line that says what it does. The
/// config mirror moves the checked radio once a write lands, so a refused
/// write leaves it where it was.
struct LoudnessSection: View {
    @CountsBody(LoudnessSection.self)
    private var countsBody

    let configStore: ConfigStore
    let setLoudness: @Sendable (BridgeLoudness) async throws -> Void
    /// Takes the error, not a rendered line, like the other Playback
    /// settings.
    let showError: @MainActor (any Error) -> Void

    @Environment(\.commandCount)
    private var commandCount
    @State
    private var write = CancellableTaskSlot()

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacSection("Loudness") {
            MacRadioRows(
                Self.choices.map(\.loudness),
                selected: configStore.config.loudness,
                choose: choose,
                words: { loudness in
                    let choice = Self.choice(loudness)
                    return .init(
                        title: choice.title,
                        note: choice.note,
                        accessibilityLabel: choice.accessibilityLabel
                    )
                }
            )
        }
    }

    /// A choice replaces the write still running for the one before it, so
    /// quick clicks land the last one clicked.
    private func choose(_ loudness: BridgeLoudness) {
        write.replace(counting: commandCount) {
            do {
                try await setLoudness(loudness)
            }
            catch {
                // A later choice replaced this write; it says what failed.
                if !Task.isCancelled { showError(error) }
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

    private static func choice(_ loudness: BridgeLoudness) -> Choice {
        guard let choice = choices.first(where: { $0.loudness == loudness })
        else {
            preconditionFailure("every loudness has a radio")
        }
        return choice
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
