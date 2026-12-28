import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("SyncActivityStore")

/// What sync is doing on this device, as core reports it: the title bar's
/// button and the panel it opens read it here. Each read has its own live
/// query in core and its own value here: the indicator, whether a pass
/// moves, each transfer line and the Downloading metadata line.
@MainActor
@Observable
public final class SyncActivityStore {
    /// What the indicator shows: sync's failure, its ring, whether it shows
    /// the pause symbol and whether metadata only waits.
    public private(set) var indicator: BridgeSyncIndicator?
    /// Whether the panel's Syncing changes line shows: coven's sync state is
    /// syncing, or bae sends a picture.
    public private(set) var syncing: Bool
    /// The Uploading line, while its batch holds a release.
    public private(set) var uploads: BridgeUploadQueueActivity?
    /// The Pinning line, while its batch holds a release.
    public private(set) var pins: BridgeDownloadQueueActivity?
    /// The Moving to this device line, while its batch holds a release.
    public private(set) var movingToThisDevice: BridgeDownloadQueueActivity?
    /// The Downloading metadata line, while anyone is left to download.
    public private(set) var metadata: BridgeMetadataActivity?
    /// The share of each line's work done, by line; none for a Syncing
    /// changes line with nothing counted.
    public nonisolated let bars: LatestStream<Double>

    /// The reads that can fail, each until it is read again.
    public enum Read: CaseIterable, Sendable {
        case indicator
        case syncing
        case uploads
        case pins
        case movingToThisDevice
        case metadata
        case uploadsBar
        case pinsBar
        case movingToThisDeviceBar
        case syncingBar
    }

    private let failures = ReadFailures<Read>(logger: logger)

    /// Why a read couldn't be read, until it is read again.
    public var error: DisplayError? { failures.first }

    /// Whether `line`'s bar failed to read, until it is read again: the line
    /// draws no share and no moving bar meanwhile.
    public func barFailed(_ line: BridgeActivityLine) -> Bool {
        failures.failed(Self.barRead(line))
    }

    /// `bars` holds the share of each line's bar a preview shows.
    public init(
        indicator: BridgeSyncIndicator? = nil,
        syncing: Bool = false,
        uploads: BridgeUploadQueueActivity? = nil,
        pins: BridgeDownloadQueueActivity? = nil,
        movingToThisDevice: BridgeDownloadQueueActivity? = nil,
        metadata: BridgeMetadataActivity? = nil,
        bars: LatestStream<Double> = .activityBars()
    ) {
        self.indicator = indicator
        self.syncing = syncing
        self.uploads = uploads
        self.pins = pins
        self.movingToThisDevice = movingToThisDevice
        self.metadata = metadata
        self.bars = bars
    }

    /// The share of a line's work done, which the stream hands the native
    /// bar.
    public nonisolated func bar(_ line: BridgeActivityLine)
        -> LatestSource<Double>
    {
        bars.source(for: line.streamKey())
    }

    /// What the Activity button's ring shows for core's `ring`: the share of
    /// the line it names, from the stream that line's bar follows, or from the
    /// line's own read for Downloading metadata, and a turning arc while there
    /// is none.
    public func share(of ring: BridgeActivityRing) -> RingShare {
        let line: BridgeRingLine
        switch ring {
        case .turns: return .turning
        case .fills(let filled): line = filled
        }
        switch line {
        case .uploading:
            return .followed(bar(.uploads), turnsWithoutShare: true)
        case .pinning:
            return .followed(bar(.pins), turnsWithoutShare: true)
        case .movingToThisDevice:
            return .followed(
                bar(.movingToThisDevice),
                turnsWithoutShare: true
            )
        case .downloadingMetadata:
            return metadata.map { .fixed($0.share) } ?? .turning
        case .syncingChanges:
            return .followed(bar(.syncingChanges), turnsWithoutShare: true)
        }
    }

    public func apply(indicator: BridgeSyncIndicator) {
        self.indicator = indicator
        failures.answered(.indicator)
    }

    public func apply(syncing: Bool) {
        self.syncing = syncing
        failures.answered(.syncing)
    }

    public func apply(uploads: BridgeUploadQueueActivity?) {
        self.uploads = uploads
        failures.answered(.uploads)
    }

    public func apply(pins: BridgeDownloadQueueActivity?) {
        self.pins = pins
        failures.answered(.pins)
    }

    public func apply(movingToThisDevice: BridgeDownloadQueueActivity?) {
        self.movingToThisDevice = movingToThisDevice
        failures.answered(.movingToThisDevice)
    }

    public func apply(metadata: BridgeMetadataActivity?) {
        self.metadata = metadata
        failures.answered(.metadata)
    }

    /// The mark of the Activity button beside a problem's, by core, while
    /// `panel` is open or closed. Reads `panel` only where core's two marks
    /// differ, so that a view that asks draws again as the panel opens or
    /// closes in that case alone.
    public func mark(panel: ActivityPanelState) -> BridgeActivityMark? {
        indicator.flatMap { indicator in
            let closed = bridgeActivityMark(
                indicator: indicator,
                panelOpen: false
            )
            let open = bridgeActivityMark(
                indicator: indicator,
                panelOpen: true
            )
            guard closed != open else { return closed }
            return panel.isOpen ? open : closed
        }
    }

    public func fail(_ error: any Error, in read: Read) {
        failures.fail(error, in: read)
    }

    /// The read of `line`'s bar.
    private static func barRead(_ line: BridgeActivityLine) -> Read {
        switch line {
        case .uploads: .uploadsBar
        case .pins: .pinsBar
        case .movingToThisDevice: .movingToThisDeviceBar
        case .syncingChanges: .syncingBar
        }
    }
}

extension SyncActivityStore {
    /// Fill the lines' bars, showing a line's failed read as the panel's
    /// failure to read sync's state until the line is read again.
    public nonisolated func feedBars(
        from appHandle: AppHandle,
        bugReporter: BugReports
    ) -> LatestFeed {
        bars.feedBars(
            from: appHandle,
            bugReporter: bugReporter
        ) { [self] line, failure in
            let read = Self.barRead(line)
            if let failure {
                fail(failure, in: read)
            }
            else {
                failures.answered(read)
            }
        }
    }
}
