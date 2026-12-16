#if DEBUG
    import BaeKit
    import BaeKitServices

    extension LibrarySessionSeed {
        /// What a freshly opened library starts its stores with: uploads
        /// running, one save format and no recorded storage.
        public static let fake: LibrarySessionSeed = withStorage(nil)

        /// A freshly opened library that records `recordedStorage`, none when nil.
        public static func withStorage(
            _ recordedStorage: BridgeRecordedStorage?
        ) -> LibrarySessionSeed {
            let flac = BridgeSavePreset(
                id: "flac",
                name: "FLAC",
                codec: .flac(bitDepth: .sameAsSource)
            )
            return LibrarySessionSeed(
                uploadsPaused: false,
                saving: BridgeSaving(
                    savePresets: [flac],
                    canDeleteSavePreset: false,
                    filenamePattern: BridgeSaveFilenamePattern(
                        pieces: [],
                        note: .preview(parts: [.text(text: ".flac")]),
                        addValues: [
                            .trackNumber, .title, .artist, .album, .albumYear,
                            .releaseYear, .discNumber, .trackTotal,
                        ]
                    ),
                    folderPattern: BridgeSaveFolderPattern(
                        pieces: [],
                        note: .preview(parts: []),
                        addValues: [
                            .artist, .album, .albumYear, .releaseYear, .label,
                            .catalogNumber,
                        ]
                    ),
                    lastSavePreset: flac
                ),
                recordedStorage: recordedStorage
                    ?? BridgeRecordedStorage(location: nil, access: nil)
            )
        }
    }
#endif
