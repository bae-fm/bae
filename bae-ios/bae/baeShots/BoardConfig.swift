import BaeKit

/// The open library's settings as the library boards stand: Home music,
/// kept in Dropbox, with the settings a new library starts with.
enum BoardConfig {
    static let homeMusic = BridgeConfig(
        libraryId: BoardLibrary.libraries[0].id,
        libraryPath: BoardLibrary.libraries[0].path,
        storage: .dropbox(
            location: .appFolder,
            accountLabel: "name@example.com",
            folderLabel: nil
        ),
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
        lookupCatalogs: [
            BridgeLookupCatalogSetting(catalog: .musicBrainz, availability: .on, canChange: true),
            BridgeLookupCatalogSetting(catalog: .discogs, availability: .on, canChange: true),
        ],
        hasSourceToSearch: true,
        showRemainingTime: false,
        libraryFullWidth: false,
        albumHeadDetail: .less,
        askBeforeUnpinning: true,
        savePresets: [flac],
        filenamePieces: [],
        filenamePatternError: nil,
        folderPieces: [],
        folderPatternError: nil,
        saveExtras: BridgeSaveExtras(embedCover: true, coverFile: true, loudnessTags: true),
        lastSavePreset: flac,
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

    private static let flac = BridgeSavePreset(
        id: "flac",
        name: "FLAC",
        codec: .flac(bitDepth: .sameAsSource)
    )
}
