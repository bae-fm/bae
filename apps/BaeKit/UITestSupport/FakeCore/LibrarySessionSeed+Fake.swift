#if DEBUG
    import BaeKit
    import BaeKitServices

    extension LibrarySessionSeed {
        /// What a freshly opened library starts its stores with: uploads
        /// running, one save format and no recorded storage.
        public static let fake: LibrarySessionSeed = {
            let flac = BridgeSavePreset(
                id: "flac",
                name: "FLAC",
                codec: .flac(bitDepth: .sameAsSource)
            )
            return LibrarySessionSeed(
                uploadsPaused: false,
                saving: BridgeSaving(
                    savePresets: [flac],
                    filenamePieces: [],
                    filenamePatternError: nil,
                    folderPieces: [],
                    folderPatternError: nil,
                    lastSavePreset: flac
                ),
                recordedStorage: BridgeRecordedStorage(
                    location: nil,
                    access: nil
                )
            )
        }()
    }
#endif
