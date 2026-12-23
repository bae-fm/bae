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

    /// The reads that can fail, each until it is read again. `bars` is the
    /// stream of the transfer lines' bars.
    public enum Read: CaseIterable, Sendable {
        case indicator
        case syncing
        case uploads
        case pins
        case movingToThisDevice
        case bars
    }

    private var failures: [Read: DisplayError] = [:]

    /// Why a read couldn't be read, until it is read again.
    public var error: DisplayError? {
        Read.allCases.lazy.compactMap { self.failures[$0] }.first
    }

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
    /// the native bar. Core keys each line's bar by the
    /// line's number as decimal text.
    public nonisolated func bar(_ line: BridgeActivityLine)
        -> LatestSource<Double>
    {
        bars.source(for: String(line.rawValue))
    }

    public func apply(indicator: BridgeSyncIndicator) {
        self.indicator = indicator
        failures[.indicator] = nil
    }

    public func apply(syncing: Bool) {
        self.syncing = syncing
        failures[.syncing] = nil
    }

    public func apply(uploads: BridgeUploadQueueActivity?) {
        self.uploads = uploads
        failures[.uploads] = nil
    }

    public func apply(pins: BridgeDownloadQueueActivity?) {
        self.pins = pins
        failures[.pins] = nil
    }

    public func apply(movingToThisDevice: BridgeDownloadQueueActivity?) {
        self.movingToThisDevice = movingToThisDevice
        failures[.movingToThisDevice] = nil
    }

    public func fail(_ error: any Error, in read: Read) {
        logger.error(
            "\(String(describing: read)) read failed: \(String(reflecting: error))"
        )
        failures[read] = DisplayError(error)
    }

    /// The bars' stream answered. Bars arrive several times a second, so this
    /// writes only a failure it clears, and no view runs for the others.
    private func barsArrived() {
        if failures[.bars] != nil { failures[.bars] = nil }
    }
}

extension SyncActivityStore {
    /// Fill the transfer lines' bars, showing a failed read as the panel's
    /// failure to read sync's state.
    public nonisolated func feedBars(
        from appHandle: AppHandle,
        bugReporter: any BridgeBugReporter
    ) -> LatestFeed {
        bars.feedBars(
            from: appHandle,
            bugReporter: bugReporter,
            onRead: { [self] in barsArrived() },
            onError: { [self] error in fail(error, in: .bars) }
        )
    }
}
