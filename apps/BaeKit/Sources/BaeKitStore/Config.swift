import BaeKit
import Foundation

// MARK: - Config

public struct Config: Equatable {
    public let libraryId: String
    public let libraryPath: String
    public let discogsTokenStatus: BridgeDiscogsTokenStatus
    /// Whether Discogs can't be asked for want of a key: discogs.com is
    /// switched on without a usable one and no other source of Discogs is
    /// asked. Core decides it; the notice and the Add Discogs key buttons read
    /// this, not the status.
    public let discogsKeyNeeded: Bool
    public let pauseBetweenSides: Bool
    /// How this device's playback evens out loudness.
    public let loudness: BridgeLoudness
    /// Whether a side or disc pause ends on its own after a countdown, and how
    /// long. Settings show it only while `pauseBetweenSides` is on.
    public let sidePauseCountdown: BridgeSidePauseCountdown
    /// How many file uploads run at once, and how many downloads a pin fetches at
    /// once. Device-local (a per-machine choice), 1 up to
    /// `maxConcurrentTransfers`. The storage manager reads them here and writes
    /// through the bridge setters.
    public let maxConcurrentUploads: UInt32
    public let maxConcurrentDownloads: UInt32
    /// The most uploads, and the most downloads, core lets run at once.
    public let maxConcurrentTransfers: UInt32
    /// Whether identification starts on its own: a newly added candidate is
    /// identified as it arrives.
    public let identifyAutomatically: Bool
    /// Whether what an identification run settles on as needing nothing is
    /// imported straight away, whether the run started on its own or a person
    /// asked for it. Independent of `identifyAutomatically`.
    public let importWhenIdentified: Bool
    /// Where an import goes, shown and changed in the import pane and
    /// Settings; core reads it as each import starts.
    public let importDestination: BridgeImportDestination
    /// Where each catalog is asked, one entry for each catalog with its
    /// sources in the order the library asks them. Core folds the person's
    /// choice and the source's credentials into one availability, so the
    /// switches in Settings render this rather than working out "on and
    /// reachable" themselves.
    public let lookupCatalogs: [BridgeCatalogSources]
    /// Whether this build asks a mirror of each catalog besides the catalog's
    /// own service.
    public let hasMirrors: Bool
    /// Whether any catalog is asked, core's answer: with none, Find online
    /// has nothing to search and says so.
    public let hasSourceToSearch: Bool
    /// Whether the seek bar's leading label counts down the time remaining
    /// instead of showing the time elapsed. A per-device preference, a column
    /// of this device's `preferences` row, so the bar reads it here rather
    /// than keeping a copy of its own.
    public let showRemainingTime: Bool
    /// Whether the library page spans the window's full width instead of
    /// centering its content in a width-capped column. A per-device
    /// preference, a column of this device's `preferences` row, read here by
    /// the library page.
    public let libraryFullWidth: Bool
    /// How much the Mac's album page shows of a release under its artist and
    /// year: the Detail setting. A per-device preference, a column of this
    /// device's `preferences` row, read here by the album page and by
    /// Appearance.
    public let albumHeadDetail: BridgeAlbumHeadDetail
    /// Whether Unpin asks before removing a release's files from this device.
    public let askBeforeUnpinning: Bool
    /// The cover and loudness settings every save format shares.
    public let saveExtras: BridgeSaveExtras
    /// Whether playing on a network receiver is available. Core enforces it —
    /// while off it runs no discovery and refuses to start a session — so the
    /// playback bar reads this only to decide whether to show its Play on control.
    public let castEnabled: Bool
    /// What a track a Cast or UPnP device can't play directly is converted
    /// to. Core applies it per device flavor, from the next track loaded.
    public let castTranscodeFormat: BridgeCastTranscodeFormat
    public let mcp: BridgeMcpConfig
    public let subsonic: BridgeSubsonicConfig

    public init(bridge: BridgeConfig) {
        libraryId = bridge.libraryId
        libraryPath = bridge.libraryPath
        discogsTokenStatus = bridge.discogsTokenStatus
        discogsKeyNeeded = bridge.discogsKeyNeeded
        pauseBetweenSides = bridge.pauseBetweenSides
        loudness = bridge.loudness
        sidePauseCountdown = bridge.sidePauseCountdown
        maxConcurrentUploads = bridge.maxConcurrentUploads
        maxConcurrentDownloads = bridge.maxConcurrentDownloads
        maxConcurrentTransfers = bridge.maxConcurrentTransfers
        identifyAutomatically = bridge.identifyAutomatically
        importWhenIdentified = bridge.importWhenIdentified
        importDestination = bridge.importDestination
        lookupCatalogs = bridge.lookupCatalogs
        hasMirrors = bridge.hasMirrors
        hasSourceToSearch = bridge.hasSourceToSearch
        showRemainingTime = bridge.showRemainingTime
        libraryFullWidth = bridge.libraryFullWidth
        albumHeadDetail = bridge.albumHeadDetail
        askBeforeUnpinning = bridge.askBeforeUnpinning
        saveExtras = bridge.saveExtras
        castEnabled = bridge.castEnabled
        castTranscodeFormat = bridge.castTranscodeFormat
        mcp = bridge.mcp
        subsonic = bridge.subsonic
    }
}
