#if DEBUG
    import BaeKit
    import BaeKitServices

    extension LibrarySessionSeed {
        /// What a freshly opened library starts its stores with: uploads
        /// running, one save format, core's default name patterns and no
        /// recorded storage.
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
                    filenamePattern: fakeFilenamePattern(codec: flac.codec),
                    folderPattern: BridgeSaveFolderPattern(
                        pieces: [
                            .value(value: .artist), .text(text: " - "),
                            .value(value: .album),
                        ],
                        note: .preview(parts: [
                            .artistName, .text(text: " - "), .albumTitle,
                        ]),
                        addValues: [
                            .albumYear, .releaseYear, .label, .catalogNumber,
                        ]
                    ),
                    lastSavePreset: flac
                ),
                recordedStorage: recordedStorage
                    ?? BridgeRecordedStorage(location: nil, access: nil)
            )
        }

        /// The file name pattern a new library starts with, as it reads while
        /// saves start in `codec`. The pieces mirror bae-preferences' default.
        public static func fakeFilenamePattern(codec: BridgeSaveCodec)
            -> BridgeSaveFilenamePattern
        {
            BridgeSaveFilenamePattern(
                pieces: [
                    .value(value: .trackNumber), .text(text: " "),
                    .value(value: .title),
                ],
                note: .preview(parts: [
                    .text(text: "04 "), .trackTitle,
                    .text(text: "." + bridgeSaveCodecExtension(codec: codec)),
                ]),
                addValues: [
                    .artist, .album, .albumYear, .releaseYear, .discNumber,
                    .trackTotal,
                ]
            )
        }
    }
#endif
