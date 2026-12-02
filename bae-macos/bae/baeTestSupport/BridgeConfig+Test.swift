import BaeKit

extension BridgeConfig {
    /// The configuration of a freshly opened library in a test: every setting
    /// at core's default, with both metadata catalogs asked. A test names only
    /// what it reads: the library's id and path, its storage, and how many
    /// uploads and downloads run at once.
    static func test(
        libraryId: String = "lib-test",
        libraryPath: String = "/tmp/test",
        storage: BridgeStorageLocation? = nil,
        maxConcurrentTransfersInUse: UInt32 = 3
    ) -> BridgeConfig {
        let asked = { (catalog: BridgeLookupCatalog) in
            BridgeLookupCatalogSetting(
                catalog: catalog,
                availability: .on,
                canChange: true
            )
        }
        return BridgeConfig(
            libraryId: libraryId,
            libraryPath: libraryPath,
            storage: storage,
            storageAccess: nil,
            pauseBetweenSides: false,
            loudness: .album,
            sidePauseCountdown: .off,
            maxConcurrentUploads: maxConcurrentTransfersInUse,
            maxConcurrentDownloads: maxConcurrentTransfersInUse,
            maxConcurrentTransfers: 8,
            identifyAutomatically: true,
            importWhenIdentified: false,
            importDestination: .cloud,
            lookupCatalogs: [asked(.musicBrainz), asked(.discogs)],
            hasSourceToSearch: true,
            showRemainingTime: false,
            libraryFullWidth: false,
            albumHeadDetail: .less,
            askBeforeUnpinning: true,
            savePresets: [],
            filenamePieces: [],
            filenamePatternError: .empty,
            folderPieces: [
                .value(value: .artist), .text(text: " - "),
                .value(value: .album),
            ],
            folderPatternError: nil,
            saveExtras: BridgeSaveExtras(
                embedCover: true,
                coverFile: true,
                loudnessTags: true
            ),
            lastSavePreset: BridgeSavePreset(
                id: "flac",
                name: "FLAC",
                codec: .flac(bitDepth: .sameAsSource)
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
