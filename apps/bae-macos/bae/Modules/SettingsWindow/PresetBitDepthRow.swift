import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

/// The bit-depth row for lossless presets: the source's depth, or 16-bit.
struct PresetBitDepthRow: View {
    @CountsBody(PresetBitDepthRow.self)
    private var countsBody

    let bitDepth: BridgeSaveBitDepth
    /// What the format's sheets share: a choice here takes a turn among its
    /// writes, and its pop-up keeps the chosen line there.
    let writes: SavePresetWrites
    let changeQuality: @MainActor (BridgeSaveQuality) async throws -> Void
    @Environment(\.commandCount)
    private var commandCount
    /// What the pop-up writes with.
    @State
    private var write = LatestActionSlot<
        @MainActor (BridgeSaveBitDepth) async throws -> Void
    >()

    /// The bit depths the pop-up offers.
    @MacPopUpBuilder<BridgeSaveBitDepth>
    static var options: [MacPopUpEntry<BridgeSaveBitDepth>] {
        MacPopUpOption(
            verbatim: BridgeSaveBitDepth.sameAsSource.label,
            value: BridgeSaveBitDepth.sameAsSource
        )
        MacPopUpOption(
            verbatim: BridgeSaveBitDepth.bits16.label,
            value: BridgeSaveBitDepth.bits16
        )
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow("Bit depth") {
            PresetPopUpButton(
                "Bit depth",
                value: bitDepth,
                choice: writes.bitDepthChoice,
                write: write.keep {
                    [writes, commandCount, changeQuality] bitDepth in
                    try await writes.turns.perform(counting: commandCount) {
                        try await changeQuality(.bitDepth(bitDepth: bitDepth))
                    }
                }
            ) {
                Self.options
            }
        }
    }
}
