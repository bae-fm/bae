import BaeKit

@testable import bae

extension BridgeSaving {
    /// How a freshly opened library in a test saves: one format, the file
    /// name pattern empty (which cannot name a file) and the folder pattern
    /// at core's default.
    static var test: BridgeSaving {
        let flac = BridgeSavePreset(
            id: "flac",
            name: "FLAC",
            codec: .flac(bitDepth: .sameAsSource)
        )
        return BridgeSaving(
            savePresets: [flac],
            filenamePieces: [],
            filenamePatternError: .empty,
            folderPieces: [
                .value(value: .artist), .text(text: " - "),
                .value(value: .album),
            ],
            folderPatternError: nil,
            lastSavePreset: flac
        )
    }
}
