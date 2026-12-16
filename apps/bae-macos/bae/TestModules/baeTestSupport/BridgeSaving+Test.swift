import BaeKit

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
            canDeleteSavePreset: false,
            filenamePattern: BridgeSaveFilenamePattern(
                pieces: [],
                note: .invalid(error: .empty),
                addValues: [
                    .trackNumber, .title, .artist, .album, .albumYear,
                    .releaseYear, .discNumber, .trackTotal,
                ]
            ),
            folderPattern: BridgeSaveFolderPattern(
                pieces: [
                    .value(value: .artist), .text(text: " - "),
                    .value(value: .album),
                ],
                note: .preview(parts: [
                    .artistName, .text(text: " - "), .albumTitle,
                ]),
                addValues: [.albumYear, .releaseYear, .label, .catalogNumber]
            ),
            lastSavePreset: flac
        )
    }
}
