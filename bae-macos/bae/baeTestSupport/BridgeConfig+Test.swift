import BaeKit

@testable import bae

extension BridgeConfig {
    /// The configuration of a freshly opened library in a test: every setting
    /// at core's default, with both metadata catalogs asked. A test names
    /// only its storage.
    static func test(storage: BridgeStorageLocation? = nil) -> BridgeConfig {
        BridgeConfig(
            libraryId: "lib-test",
            libraryPath: "/tmp/test",
            storage: storage,
            storageAccess: nil,
            pauseBetweenSides: false,
            loudness: .album,
            sidePauseCountdown: .off,
            maxConcurrentUploads: 3,
            maxConcurrentDownloads: 3,
            maxConcurrentTransfers: 8,
            identifyAutomatically: true,
            importWhenIdentified: false,
            importDestination: .cloud,
            lookupCatalogs: PreviewData.lookupCatalogs(),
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
            saveExtras: PreviewData.saveExtras,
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
