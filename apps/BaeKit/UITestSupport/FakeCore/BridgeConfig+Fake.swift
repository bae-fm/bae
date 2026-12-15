#if DEBUG
    import BaeKit
    import BaeKitServices

    extension BridgeConfig {
        /// The configuration of a freshly opened library: every setting at
        /// core's default, with both metadata catalogs asked.
        public static func fake(libraryId: String = "library-1") -> BridgeConfig {
            BridgeConfig(
                libraryId: libraryId,
                libraryPath: "/libraries/\(libraryId)",
                pauseBetweenSides: false,
                loudness: .album,
                sidePauseCountdown: .off,
                maxConcurrentUploads: 3,
                maxConcurrentDownloads: 3,
                maxConcurrentTransfers: 8,
                identifyAutomatically: true,
                importWhenIdentified: false,
                importDestination: .cloud,
                lookupCatalogs: [
                    BridgeLookupCatalogSetting(
                        catalog: .musicBrainz,
                        availability: .on,
                        canChange: true
                    ),
                    BridgeLookupCatalogSetting(
                        catalog: .discogs,
                        availability: .on,
                        canChange: true
                    ),
                ],
                hasSourceToSearch: true,
                showRemainingTime: false,
                libraryFullWidth: false,
                albumHeadDetail: .less,
                askBeforeUnpinning: true,
                saveExtras: BridgeSaveExtras(
                    embedCover: true,
                    coverFile: true,
                    loudnessTags: true
                ),
                castEnabled: false,
                castTranscodeFormat: .mp3,
                mcp: BridgeMcpConfig(enabled: false, port: 47777),
                subsonic: BridgeSubsonicConfig(
                    enabled: false,
                    port: 4533,
                    username: "",
                    network: .thisMachine
                ),
                discogsTokenStatus: .notConfigured,
                discogsUsable: false
            )
        }
    }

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
                recordedStorage: BridgeRecordedStorage(location: nil, access: nil)
            )
        }()
    }
#endif
