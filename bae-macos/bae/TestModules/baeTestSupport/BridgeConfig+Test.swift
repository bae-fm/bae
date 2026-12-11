import BaeKit

@testable import MacServices

extension BridgeConfig {
    /// The configuration of a freshly opened library in a test: every setting
    /// at core's default, with both metadata catalogs asked. A test names
    /// nothing.
    static func test() -> BridgeConfig {
        BridgeConfig(
            libraryId: "lib-test",
            libraryPath: "/tmp/test",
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
            saveExtras: PreviewData.saveExtras,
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
