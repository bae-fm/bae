import BaeKit

/// The open library's settings as the library boards stand: Home music,
/// kept in Dropbox, with the settings a new library starts with.
enum BoardConfig {
    static let homeMusic = BridgeConfig(
        libraryId: BoardLibrary.libraries[0].id,
        libraryPath: BoardLibrary.libraries[0].path,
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
            BridgeCatalogSources(
                catalog: .musicBrainz,
                sources: [
                    BridgeCatalogSource(service: .official, availability: .on, canChange: true)
                ]
            ),
            BridgeCatalogSources(
                catalog: .discogs,
                sources: [
                    BridgeCatalogSource(service: .official, availability: .on, canChange: true)
                ]
            ),
        ],
        hasMirrors: false,
        hasSourceToSearch: true,
        discogsKeyNeeded: false,
        showRemainingTime: false,
        libraryFullWidth: false,
        albumHeadDetail: .less,
        askBeforeUnpinning: true,
        saveExtras: BridgeSaveExtras(embedCover: true, coverFile: true, loudnessTags: true),
        castEnabled: false,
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

    /// How the library saves as the boards show it.
    static let saving = BridgeSaving(
        savePresets: [flac],
        canDeleteSavePreset: false,
        filenamePattern: BridgeSaveFilenamePattern(
            pieces: [],
            note: .invalid(error: .empty),
            addValues: [
                .trackNumber, .title, .artist, .album, .albumYear, .releaseYear,
                .discNumber, .trackTotal,
            ]
        ),
        folderPattern: BridgeSaveFolderPattern(
            pieces: [],
            note: .invalid(error: .empty),
            addValues: [.artist, .album, .albumYear, .releaseYear, .label, .catalogNumber]
        ),
        lastSavePreset: flac
    )

    /// The storage the library records as the boards show it.
    static let recordedStorage = BridgeRecordedStorage(
        location: .dropbox(
            location: .appFolder,
            accountLabel: "name@example.com",
            folderLabel: nil
        ),
        access: nil
    )

    private static let flac = BridgeSavePreset(
        id: "flac",
        name: "FLAC",
        codec: .flac(bitDepth: .sameAsSource)
    )
}
