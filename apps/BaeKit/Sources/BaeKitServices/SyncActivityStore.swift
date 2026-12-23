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
    /// stream of the transfer lines' bars, whose failures name no line: it
    /// counts as read again once every line has a bar.
    public enum Read: CaseIterable, Sendable {
        case indicator
        case syncing
        case uploads
        case pins
        case movingToThisDevice
        case bars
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
    /// the native bar. Core keys each line's bar by the
    /// line's number as decimal text.
    public nonisolated func bar(_ line: BridgeActivityLine)
        -> LatestSource<Double>
    {
        bars.source(for: String(line.rawValue))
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

    private static let barLines: [BridgeActivityLine] = [
        .uploads, .pins, .movingToThisDevice,
    ]

    /// Clear the bars' failed read once every line has a bar, since core
    /// takes a line's bar out of the stream when a read of the line fails. The
    /// line may have its bar back before the app pulls the failure. Core also
    /// writes that bar again, from the rows it read before, when the line's
    /// transfer progresses, so this can clear before the line is read again.
    private func clearBarsFailureOnceRead() {
        guard Self.barLines.allSatisfy({ bar($0).holdsValue }) else { return }
        failures.answered(.bars)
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
            onRead: { [self] in clearBarsFailureOnceRead() },
            onError: { [self] error in
                fail(error, in: .bars)
                clearBarsFailureOnceRead()
            }
        )
    }
}
