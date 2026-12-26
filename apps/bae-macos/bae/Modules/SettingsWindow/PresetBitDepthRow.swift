import BaeKit
import BaeKitViews
import SwiftUI

/// The bit-depth row for lossless presets: the source's depth, or 16-bit.
struct PresetBitDepthRow: View {
    @CountsBody(PresetBitDepthRow.self)
    private var countsBody

    let preset: BridgeSavePreset
    let bitDepth: BridgeSaveBitDepth
    let update: @MainActor (BridgeSavePreset) async throws -> Void
    /// What the pop-up writes with.
    @State
    private var action = PresetWrite<BridgeSaveBitDepth>()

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
                action: action,
                write: { bitDepth in
                    var changed = preset
                    changed.codec = preset.codec.with(bitDepth: bitDepth)
                    try await update(changed)
                }
            ) {
                Self.options
            }
        }
    }
}
