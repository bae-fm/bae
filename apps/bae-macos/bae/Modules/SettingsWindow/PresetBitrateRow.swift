import BaeKit
import BaeKitViews
import SwiftUI

/// The bitrate row for lossy presets: a pop-up of the bitrates the format's
/// encoder writes, as core lists them.
struct PresetBitrateRow: View {
    @CountsBody(PresetBitrateRow.self)
    private var countsBody

    let preset: BridgeSavePreset
    let bitrate: UInt32
    let accepted: [UInt32]
    let update: @MainActor (BridgeSavePreset) async throws -> Void
    /// What the pop-up writes with.
    @State
    private var action = PresetWrite<UInt32>()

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
                action: action,
                write: { bitrate in
                    var changed = preset
                    changed.codec = preset.codec.with(bitrateKbps: bitrate)
                    try await update(changed)
                }
            ) {
                Self.options(accepted)
            }
        }
    }
}
