import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("SyncActivityStore")

/// What sync is doing on this device, as core reports it: the title bar's
/// button and the panel it opens read it here. Each read has its own live
/// query in core and its own value here: the indicator, whether a pass
/// moves, and each transfer line.
@MainActor
@Observable
public final class SyncActivityStore {
    /// What the indicator shows: sync's failure, whether it spins and
    /// whether it shows the pause symbol.
    public private(set) var indicator: BridgeSyncIndicator?
    /// Whether coven's sync state is syncing: the panel's Syncing changes
    /// line shows while it is.
    public private(set) var syncing: Bool
    /// The Uploading line, while its batch holds a release.
    public private(set) var uploads: BridgeUploadQueueActivity?
    /// The Pinning line, while its batch holds a release.
    public private(set) var pins: BridgeDownloadQueueActivity?
    /// The Moving to this device line, while its batch holds a release.
    public private(set) var movingToThisDevice: BridgeDownloadQueueActivity?
    /// The share of each transfer line's batch bytes done, by line.
    public nonisolated let bars: LatestStream<Double>

    /// The reads that can fail, each until it is read again.
    public enum Read: CaseIterable, Sendable {
        case indicator
        case syncing
        case uploads
        case pins
        case movingToThisDevice
        case uploadsBar
        case pinsBar
        case movingToThisDeviceBar
    }

    private let failures = ReadFailures<Read>(logger: logger)

    /// Why a read couldn't be read, until it is read again.
    public var error: DisplayError? { failures.first }

    /// `bars` holds the share of each line's batch a preview shows.
    public init(
        indicator: BridgeSyncIndicator? = nil,
        syncing: Bool = false,
        uploads: BridgeUploadQueueActivity? = nil,
        pins: BridgeDownloadQueueActivity? = nil,
        movingToThisDevice: BridgeDownloadQueueActivity? = nil,
        bars: LatestStream<Double> = .activityBars()
    ) {
        self.indicator = indicator
        self.syncing = syncing
        self.uploads = uploads
        self.pins = pins
        self.movingToThisDevice = movingToThisDevice
        self.bars = bars
    }

    /// The share of a transfer line's batch bytes done, which the stream hands
    /// the native bar.
    public nonisolated func bar(_ line: BridgeActivityLine)
        -> LatestSource<Double>
    {
        bars.source(for: line.streamKey())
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

    public func fail(_ error: any Error, in read: Read) {
        failures.fail(error, in: read)
    }

    /// The read of `line`'s bar.
    private static func barRead(_ line: BridgeActivityLine) -> Read {
        switch line {
        case .uploads: .uploadsBar
        case .pins: .pinsBar
        case .movingToThisDevice: .movingToThisDeviceBar
        }
    }
}

extension SyncActivityStore {
    /// Fill the transfer lines' bars, showing a line's failed read as the
    /// panel's failure to read sync's state until the line is read again.
    public nonisolated func feedBars(
        from appHandle: AppHandle,
        bugReporter: any BridgeBugReporter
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
