import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

/// The bitrate row for lossy presets: a pop-up of the bitrates the format's
/// encoder writes, as core lists them.
struct PresetBitrateRow: View {
    @CountsBody(PresetBitrateRow.self)
    private var countsBody

    let bitrate: UInt32
    let accepted: [UInt32]
    /// What the format's sheets share: a choice here takes a turn among its
    /// writes, and its pop-up keeps the chosen line there.
    let writes: SavePresetWrites
    let changeQuality: @MainActor (BridgeSaveQuality) async throws -> Void
    @Environment(\.commandCount)
    private var commandCount
    /// What the pop-up writes with.
    @State
    private var write = LatestActionSlot<
        @MainActor (UInt32) async throws -> Void
    >()

    /// The bitrates of `accepted` as the pop-up offers them.
    @MacPopUpBuilder<UInt32>
    static func options(_ accepted: [UInt32]) -> [MacPopUpEntry<UInt32>] {
        for kbps in accepted {
            MacPopUpOption(
                verbatim: String(localized: "\(Int(kbps)) kbps"),
                value: kbps
            )
        }
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow("Bitrate") {
            PresetPopUpButton(
                "Bitrate",
                value: bitrate,
                choice: writes.bitrateChoice,
                write: write.keep {
                    [writes, commandCount, changeQuality] bitrate in
                    try await writes.turns.perform(counting: commandCount) {
                        try await changeQuality(
                            .bitrateKbps(bitrateKbps: bitrate)
                        )
                    }
                }
            ) {
                Self.options(accepted)
            }
        }
    }
}
