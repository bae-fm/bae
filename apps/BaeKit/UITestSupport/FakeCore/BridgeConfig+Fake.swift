#if DEBUG
    import BaeKit
    import BaeKitServices

    extension BridgeConfig {
        /// The configuration of a freshly opened library: every setting at
        /// core's default. MusicBrainz is asked, and Discogs, which has no
        /// key, is not configured.
        public static func fake(
            libraryId: String = "library-1",
            castEnabled: Bool = false,
            pauseBetweenSides: Bool = false
        ) -> BridgeConfig {
            BridgeConfig(
                libraryId: libraryId,
                libraryPath: "/libraries/\(libraryId)",
                pauseBetweenSides: pauseBetweenSides,
                loudness: .album,
                sidePauseCountdown: .off,
                maxConcurrentUploads: 3,
                maxConcurrentDownloads: 3,
                maxConcurrentTransfers: 8,
                identifyAutomatically: true,
                importWhenIdentified: false,
                importDestination: .cloud,
                lookupCatalogs: [
                    BridgeCatalogSources(
                        catalog: .musicBrainz,
                        sources: [
                            BridgeCatalogSource(
                                service: .official,
                                availability: .on,
                                canChange: false
                            )
                        ]
                    ),
                    BridgeCatalogSources(
                        catalog: .discogs,
                        sources: [
                            BridgeCatalogSource(
                                service: .official,
                                availability: .notConfigured,
                                canChange: true
                            )
                        ]
                    ),
                ],
                hasMirrors: false,
                hasSourceToSearch: true,
                discogsKeyNeeded: true,
                showRemainingTime: false,
                libraryFullWidth: false,
                albumHeadDetail: .less,
                askBeforeUnpinning: true,
                saveExtras: BridgeSaveExtras(
                    embedCover: true,
                    coverFile: true,
                    loudnessTags: true
                ),
                castEnabled: castEnabled,
                castTranscodeFormat: .mp3,
                mcp: BridgeMcpConfig(enabled: false, port: 47777),
                subsonic: BridgeSubsonicConfig(
                    enabled: false,
                    port: 4533,
                    username: "",
                    network: .thisMachine
                ),
                discogsTokenStatus: .notConfigured
            )
        }
    }
#endif
