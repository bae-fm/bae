import BaeKit
import Foundation
import Observation
import os

#if os(macOS)
    import AppKit
#endif

private let logger = Logger.bae("LatestValues")

// The Swift attach API for the bridge's fast value streams: values core
// sends many times a second (transfer bytes and rates, file shares, export
// percents, import percents, a library open's steps) arrive at most four
// times a second for each key, pulled through `ScreenSubscription` as every
// screen value is, and the stream hands each one on the main actor to the
// native views following its key (`ValueFollowing`), which glide to it.
// App code passes streams and sources around; nothing SwiftUI observes
// holds a value. `scripts/fast-value-stream-boundary.py` keeps the bridge's
// stream inside the attach API.

/// One component's fast stream, which is pulled like every other bridge pull
/// object: each pull answers the keys that changed with their values.
public protocol FastStream: PulledSubscription {
    associatedtype FastValue: Sendable
    static func keyed(_ changes: Value) -> [(key: Data, value: FastValue?)]
}

extension FastValueStream: FastStream {
    public static func keyed(
        _ changes: [BridgeFastValueChange]
    ) -> [(key: Data, value: BridgeFastValue?)] {
        changes.map { (key: $0.key, value: $0.value) }
    }
}

extension TrackBufferedStream: FastStream {
    public static func keyed(
        _ changes: [BridgeTrackBufferedChange]
    ) -> [(key: Data, value: BridgeTrackBuffered?)] {
        changes.map { (key: $0.key, value: $0.value) }
    }
}

extension TransfersFastValueStream: FastStream {
    public static func keyed(
        _ changes: [BridgeTransfersFastValueChange]
    ) -> [(key: Data, value: BridgeTransfersFastValue?)] {
        changes.map { (key: $0.key, value: $0.value) }
    }
}

#if os(macOS)
    extension ImportFastValueStream: FastStream {
        public static func keyed(
            _ changes: [BridgeImportFastValueChange]
        ) -> [(key: Data, value: BridgeImportFastValue?)] {
            changes.map { (key: $0.key, value: $0.value) }
        }
    }

    extension ReleaseSaveShareStream: FastStream {
        public static func keyed(
            _ changes: [ReleaseSaveShareChange]
        ) -> [(key: Data, value: Double?)] {
            changes.map { (key: $0.key, value: $0.value) }
        }
    }
#endif

extension BridgeStorageSetupStream: FastStream {
    public static func keyed(
        _ changes: [BridgeStorageSetupChange]
    ) -> [(key: Data, value: BridgeStorageSetupProgress?)] {
        changes.map { (key: $0.key, value: $0.value) }
    }
}

/// The values of each key of one fast stream, handed to the native views
/// that draw a key. Until it is fed it holds nothing, and a shot's holds
/// fixed values that nothing feeds. It keeps each key's latest value, so a
/// view that starts to follow a key shows what the key holds at once.
public final class LatestStream<Value: Sendable & Equatable>: Sendable {
    private enum Backing {
        case unfed
        case fixed
        case fed
    }

    private struct Held {
        var backing: Backing
        var values: [Data: Value]
        /// Whether the feed has pulled a value of another kind.
        var pulledAnotherKind = false
    }

    let routes = KeyRoutes<Value>()
    private let read: @Sendable (any Sendable) -> Value?
    /// The failed read a fed value tells for its key, in place of a value.
    private let failure: @Sendable (any Sendable) -> (any Error)?
    /// Whether a fed value tells that its key has no value, though its read
    /// answered.
    private let absent: @Sendable (any Sendable) -> Bool
    private let held: OSAllocatedUnfairLock<Held>

    /// `read` answers the value a stream of this kind holds, out of the
    /// component's values it is fed, `failure` the failed read such a value
    /// tells instead and `absent` whether it tells that its key has none,
    /// for a stream whose values can.
    private init<Fast: Sendable>(
        holding values: [Data: Value],
        written: Bool = false,
        failure: @escaping @Sendable (Fast) -> (any Error)? = {
            (_: Fast) in nil
        },
        absent: @escaping @Sendable (Fast) -> Bool = { (_: Fast) in false },
        read: @escaping @Sendable (Fast) -> Value?
    ) {
        self.read = { ($0 as? Fast).flatMap(read) }
        self.failure = { ($0 as? Fast).flatMap(failure) }
        self.absent = { ($0 as? Fast).map(absent) ?? false }
        held = OSAllocatedUnfairLock(
            uncheckedState: Held(
                backing: values.isEmpty && !written ? .unfed : .fixed,
                values: values
            )
        )
    }

    /// One key of the stream, for the native view that draws it.
    public func source(for key: Data) -> LatestSource<Value> {
        LatestSource(stream: self, key: key)
    }

    /// The key a file's, release's or track's id names, as its UTF-8 bytes.
    public func source(for key: String) -> LatestSource<Value> {
        source(for: Data(key.utf8))
    }

    /// Values a preview holds under text ids, under each id's UTF-8 bytes.
    fileprivate static func keyed(_ values: [String: Value]) -> [Data: Value] {
        Dictionary(
            uniqueKeysWithValues: values.map { (Data($0.key.utf8), $0.value) }
        )
    }

    /// The key's latest value.
    func latest(for key: Data) -> Value? {
        held.withLockUnchecked { $0.values[key] }
    }

    /// Take the changes a pull answers: keep each key's latest value and
    /// hand it to the views following the key. A key whose value tells a
    /// failed read, or that it has no value, holds nothing. `reads` answers
    /// each key that got a value of the stream's kind, among them one that
    /// tells it has none, or a failed read, with the failure or none, and
    /// no key that went away. A value of another kind is a bug in the
    /// bridge: its key holds nothing, and the feed's first one is answered,
    /// for the caller to report.
    @MainActor
    fileprivate func take(
        _ changes: [(key: Data, value: (any Sendable)?)]
    ) -> (other: (any Sendable)?, reads: [(key: Data, failure: (any Error)?)]) {
        var other: (any Sendable)?
        var reads: [(key: Data, failure: (any Error)?)] = []
        let taken = changes.map { change in
            (
                key: change.key,
                value: change.value.flatMap { value -> Value? in
                    if let error = failure(value) {
                        reads.append((change.key, error))
                        return nil
                    }
                    if absent(value) {
                        reads.append((change.key, nil))
                        return nil
                    }
                    guard let kind = read(value) else {
                        other = value
                        return nil
                    }
                    reads.append((change.key, nil))
                    return kind
                }
            )
        }
        let first = held.withLockUnchecked { held -> (any Sendable)? in
            for change in taken {
                held.values[change.key] = change.value
            }
            guard other != nil, !held.pulledAnotherKind else { return nil }
            held.pulledAnotherKind = true
            return other
        }
        for change in taken {
            routes.hand(change.value, to: change.key)
        }
        return (first, reads)
    }

    /// The feed ended: hold nothing, and tell every view following a key.
    @MainActor
    fileprivate func empty() {
        held.withLockUnchecked { $0.values = [:] }
        routes.handEveryKeyNothing()
    }

    /// `fed(bugReporter:onFailedRead:_:)` for a feed whose pulled failure is
    /// a bug, which goes to `bugReporter`. `onKeyRead` hears each key that
    /// gets a value or a failed read, once the stream holds what it got,
    /// with the failure or none.
    func fed<Stream: FastStream>(
        bugReporter: BugReports,
        operation: StaticString,
        onKeyRead:
            @escaping @MainActor @Sendable (Data, (any Error)?) -> Void = {
                _,
                _ in
            },
        _ open: () -> Stream
    ) -> LatestFeed {
        let streamName = "\(Value.self)"
        let report = reporting(operation, to: bugReporter)
        return fed(
            reportBug: report,
            onKeyRead: onKeyRead,
            onFailedRead: { error in
                // The feed has no failed reads, so a pulled failure is the
                // bridge breaking its own guarantee. The pulls go on.
                _ = report(
                    AppBug(
                        "a fast value's stream answered an error",
                        error: error,
                        localDetail: "the \(streamName) stream"
                    )
                )
            },
            onOtherKind: { _ in },
            open
        )
    }

    /// Hold what `open` starts feeding, until the returned feed is
    /// cancelled or dropped, handing each pulled value to the views
    /// following its key, and each failed pull to `onFailedRead`. The first
    /// pulled value of another kind goes to `bugReporter`, and to
    /// `onFailedRead` as a failed read.
    func fed<Stream: FastStream>(
        bugReporter: BugReports,
        operation: StaticString,
        onFailedRead: @escaping @MainActor @Sendable (any Error) -> Void,
        _ open: () -> Stream
    ) -> LatestFeed {
        fed(
            reportBug: reporting(operation, to: bugReporter),
            onKeyRead: { _, _ in },
            onFailedRead: onFailedRead,
            onOtherKind: onFailedRead,
            open
        )
    }

    /// Logs a bug of `operation`, reports it to `bugReporter`, and answers the
    /// diagnostic the device shows.
    private func reporting(
        _ operation: StaticString,
        to bugReporter: BugReports
    ) -> @Sendable (AppBug) -> BridgeError {
        { bug in
            logger.reportBug(
                operation: operation,
                detail: bug,
                to: bugReporter
            )
        }
    }

    private func fed<Stream: FastStream>(
        reportBug: @escaping @Sendable (AppBug) -> BridgeError,
        onKeyRead: @escaping @MainActor @Sendable (Data, (any Error)?) -> Void,
        onFailedRead: @escaping @MainActor @Sendable (any Error) -> Void,
        onOtherKind: @escaping @MainActor @Sendable (any Error) -> Void,
        _ open: () -> Stream
    ) -> LatestFeed {
        let stream = open()
        held.withLockUnchecked { held in
            guard case .unfed = held.backing else {
                preconditionFailure("a \(Value.self) stream is fed twice")
            }
            held.backing = .fed
        }
        return LatestFeed(
            pulls: ScreenSubscription(
                changesOf: stream,
                // A fast value moves a compositor layer and counts no view
                // work, so a test has nothing of it to hold.
                unanswered: nil,
                onValue: { [self] changes in
                    let (other, reads) = take(
                        Stream.keyed(changes)
                            .map {
                                (key: $0.key, value: $0.value)
                            }
                    )
                    for (key, failure) in reads { onKeyRead(key, failure) }
                    guard let other else { return }
                    onOtherKind(
                        reportBug(
                            AppBug(
                                "a fast value's stream was fed another kind",
                                localDetail:
                                    "a \(Value.self) stream was fed \(other)"
                            )
                        )
                    )
                },
                onError: onFailedRead
            ),
            ended: { [self] in empty() }
        )
    }
}

#if DEBUG
    // periphery:ignore - tests write it, which the scan does not see.
    /// A test's writing of a stream that nothing feeds, in place of core:
    /// each value it sets reaches the views following its key at once, as a
    /// pulled value does.
    @MainActor
    public final class LatestTestWriter<Value: Sendable & Equatable> {
        public nonisolated let stream: LatestStream<Value>

        fileprivate init(stream: LatestStream<Value>) {
            self.stream = stream
        }

        /// Set `key`'s value; a stream that holds one value holds it under
        /// `""`.
        public func set(_ value: Value, for key: String = "") {
            set(value, for: Data(key.utf8))
        }

        public func set(_ value: Value, for key: Data) {
            stream.write(value, for: key)
        }

        public func remove(_ key: String = "") {
            stream.write(nil, for: Data(key.utf8))
        }
    }

    // periphery:ignore - tests write it, which the scan does not see.
    extension LatestStream {
        /// A stream a test writes, through the writer it hands back.
        @MainActor
        public static func written() -> LatestTestWriter<Value> {
            LatestTestWriter(
                stream: LatestStream(holding: [:], written: true) {
                    (_: BridgeFastValue) in nil
                }
            )
        }

        @MainActor
        fileprivate func write(_ value: Value?, for key: Data) {
            let changed = held.withLockUnchecked { held in
                guard case .fixed = held.backing else {
                    preconditionFailure("only a written stream is written")
                }
                guard held.values[key] != value else { return false }
                held.values[key] = value
                return true
            }
            if changed {
                routes.hand(value, to: key)
            }
        }
    }
#endif

/// A fed stream's feed, which stops when it is cancelled or dropped; the
/// stream then holds nothing, and every view following one of its keys is
/// handed nothing.
public final class LatestFeed: Sendable {
    private let stopPulls: @Sendable () -> Void
    private let ended: @MainActor @Sendable () -> Void

    fileprivate init<Stream: FastStream>(
        pulls: ScreenSubscription<Stream>,
        ended: @escaping @MainActor @Sendable () -> Void
    ) {
        stopPulls = { pulls.stop() }
        self.ended = ended
    }

    public func cancel() {
        end()
    }

    deinit {
        end()
    }

    private func end() {
        stopPulls()
        let ended = ended
        Task { @MainActor in ended() }
    }
}

/// The key a stream that holds one value holds it under.
private let onlyKey = Data()

extension LatestStream where Value == BridgeReleaseUploadTransfer {
    /// Each release's upload transfer, by release id; a shot's holds
    /// `values` and nothing feeds it.
    public static func releaseUploads(holding values: [String: Value] = [:])
        -> LatestStream
    {
        LatestStream(holding: keyed(values)) {
            (value: BridgeTransfersFastValue) in
            if case .releaseUpload(let transfer) = value {
                transfer
            }
            else {
                nil
            }
        }
    }
}

extension OutboxStore {
    /// Fill the releases' and the total's streams from one read of the
    /// outbox's transfers, telling `onError` each failed read.
    public nonisolated func feedTransfers(
        from appHandle: AppHandle,
        bugReporter: BugReports,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) -> [LatestFeed] {
        switch appHandle.transfers().feedOutboxTransfers() {
        case .streams(let releases, let total):
            return [
                releaseProgress.fed(
                    bugReporter: bugReporter,
                    operation: "read the releases' upload transfers",
                    onFailedRead: onError
                ) { releases },
                filesBeingSent.fed(
                    bugReporter: bugReporter,
                    operation: "read the total upload transfer",
                    onFailedRead: onError
                ) { total },
            ]
        }
    }
}

extension LatestStream where Value == BridgeUploadTransfer {
    /// The files being sent together, while any is; a shot's holds
    /// `value` and nothing feeds it.
    public static func uploadTotal(holding value: Value? = nil) -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeTransfersFastValue) in
            if case .uploadTotal(let transfer) = value {
                transfer
            }
            else {
                nil
            }
        }
    }
}

extension LatestStream where Value == Double {
    /// The share of each file in flight its object has moved, by file id; a
    /// preview's holds `values` and nothing feeds it.
    public static func fileShares(holding values: [String: Value] = [:])
        -> LatestStream
    {
        LatestStream(holding: keyed(values)) {
            (value: BridgeTransfersFastValue) in
            if case .fileShare(let fraction) = value {
                fraction
            }
            else {
                nil
            }
        }
    }

    /// The share of each Activity line's work done, under the line's
    /// `streamKey()`, none for a line with nothing counted or whose latest
    /// read failed; a preview's holds `values` and nothing feeds it.
    public static func activityBars(
        holding values: [BridgeActivityLine: Value] = [:]
    ) -> LatestStream {
        LatestStream(
            holding: Dictionary(
                uniqueKeysWithValues: values.map {
                    ($0.key.streamKey(), $0.value)
                }
            ),
            failure: { (value: BridgeFastValue) in
                if case .activityBar(.failed(let error)) = value {
                    error
                }
                else {
                    nil
                }
            },
            absent: { (value: BridgeFastValue) in
                if case .activityBar(.uncounted) = value {
                    true
                }
                else {
                    false
                }
            },
            read: { (value: BridgeFastValue) in
                if case .activityBar(.share(let fraction)) = value {
                    fraction
                }
                else {
                    nil
                }
            }
        )
    }

    /// Fill with the Activity lines' bars, telling `onBar` each line that
    /// gets one: why the line's latest read failed, or none for a read that
    /// answered.
    public func feedBars(
        from appHandle: AppHandle,
        bugReporter: BugReports,
        onBar:
            @escaping @MainActor @Sendable (
                BridgeActivityLine, (any Error)?
            ) -> Void
    ) -> LatestFeed {
        // The lines' keys cross the bridge once here: the feed reports a key
        // with each value.
        let lines = Dictionary(
            uniqueKeysWithValues: BridgeActivityLine.allCases.map {
                ($0.streamKey(), $0)
            }
        )
        return fed(
            bugReporter: bugReporter,
            operation: "read the Activity transfer bars",
            onKeyRead: { key, failure in
                guard let line = lines[key] else {
                    logger.reportBug(
                        operation: "read the Activity transfer bars",
                        detail: AppBug(
                            "no Activity line has a fast value's key",
                            localDetail: "the key \(Array(key))"
                        ),
                        to: bugReporter
                    )
                    return
                }
                onBar(line, failure)
            },
            { appHandle.feedActivityBars() }
        )
    }

    /// Fill with the files being sent.
    public func feedUploads(
        from appHandle: AppHandle,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read the upload file shares"
        ) {
            appHandle.transfers().feedUploadFileShares()
        }
    }

    /// Fill with the files being downloaded to keep whole.
    public func feedPins(
        from appHandle: AppHandle,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read the pin file shares"
        ) {
            appHandle.transfers().feedPinFileShares()
        }
    }
}

extension LatestStream where Value == BridgeDownloadTransferProgress {
    /// Each downloading release's bytes and rate, by release id; a
    /// preview's holds `values` and nothing feeds it.
    public static func downloads(holding values: [String: Value] = [:])
        -> LatestStream
    {
        LatestStream(holding: keyed(values)) {
            (value: BridgeTransfersFastValue) in
            if case .download(let progress) = value {
                progress
            }
            else {
                nil
            }
        }
    }

    /// Fill from core.
    public func feed(
        from appHandle: AppHandle,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read the download transfers"
        ) {
            appHandle.transfers().feedDownloadTransfers()
        }
    }
}

extension LatestStream where Value == BridgeMoveToThisDeviceProgress {
    /// How far each release moving to This Mac has downloaded, by release id;
    /// a shot's holds `values` and nothing feeds it.
    public static func movesToThisDevice(holding values: [String: Value] = [:])
        -> LatestStream
    {
        LatestStream(holding: keyed(values)) {
            (value: BridgeTransfersFastValue) in
            if case .moveToThisDevice(let progress) = value {
                progress
            }
            else {
                nil
            }
        }
    }
}

extension LatestStream where Value == UInt8 {
    /// Each exporting release's percent, by release id; a shot's holds
    /// `values` and nothing feeds it.
    public static func exportPercents(holding values: [String: Value] = [:])
        -> LatestStream
    {
        LatestStream(holding: keyed(values)) {
            (value: BridgeTransfersFastValue) in
            if case .exportPercent(let percent) = value {
                percent
            }
            else {
                nil
            }
        }
    }

    #if os(macOS)
        /// Fill from core.
        public func feed(
            from appHandle: AppHandle,
            bugReporter: BugReports
        ) -> LatestFeed {
            fed(
                bugReporter: bugReporter,
                operation: "read the export percents"
            ) {
                appHandle.transfers().feedExportPercents()
            }
        }
    #endif
}

#if os(macOS)
    extension LatestStream where Value == UInt32 {
        /// How far through its step each running import is, by candidate key;
        /// a shot's holds `values` and nothing feeds it.
        public static func importPercents(holding values: [Data: Value] = [:])
            -> LatestStream
        {
            LatestStream(holding: values) {
                (value: BridgeImportFastValue) in
                if case .importPercent(let percent) = value {
                    percent
                }
                else {
                    nil
                }
            }
        }

        /// Fill from core.
        public func feed(
            from appHandle: AppHandle,
            bugReporter: BugReports
        ) -> LatestFeed {
            fed(
                bugReporter: bugReporter,
                operation: "read the import percents"
            ) {
                appHandle.import().feedImportPercents()
            }
        }
    }
#endif

#if os(macOS)
    extension LatestStream where Value == Double {
        /// The share of its listed folders each folder scan has read, by
        /// watched folder path, and under the empty key over all of them; a
        /// shot's holds `values` and nothing feeds it.
        public static func folderScanShares(holding values: [Data: Value] = [:])
            -> LatestStream
        {
            LatestStream(holding: values) {
                (value: BridgeImportFastValue) in
                if case .folderScanCount(let count) = value {
                    count.share
                }
                else {
                    nil
                }
            }
        }

        /// Fill from core.
        public func feedFolderScans(
            from appHandle: AppHandle,
            bugReporter: BugReports
        ) -> LatestFeed {
            fed(
                bugReporter: bugReporter,
                operation: "read the folder scans' shares"
            ) {
                appHandle.import().feedFolderScanCounts()
            }
        }
    }

    extension LatestStream where Value == Double {
        /// The share of its audio each running release save has measured, by
        /// release id; a shot's holds `values` and nothing feeds it.
        public static func releaseSaveShares(
            holding values: [Data: Value] = [:]
        )
            -> LatestStream
        {
            LatestStream(holding: values) { (share: Double) in share }
        }

        /// Fill from core.
        public func feedReleaseSaves(
            from editing: any BridgeEditingProtocol,
            bugReporter: BugReports
        ) -> LatestFeed {
            fed(
                bugReporter: bugReporter,
                operation: "read the release saves' shares"
            ) {
                editing.feedReleaseSaveShares()
            }
        }
    }

    extension LatestStream where Value == BridgeFolderScanCount {
        /// How many of its listed folders each folder scan has read, by
        /// watched folder path, and under the empty key over all of them; a
        /// shot's holds `values` and nothing feeds it.
        public static func folderScanCounts(holding values: [Data: Value] = [:])
            -> LatestStream
        {
            LatestStream(holding: values) {
                (value: BridgeImportFastValue) in
                if case .folderScanCount(let count) = value {
                    count
                }
                else {
                    nil
                }
            }
        }

        /// Fill from core.
        public func feed(
            from appHandle: AppHandle,
            bugReporter: BugReports
        ) -> LatestFeed {
            fed(
                bugReporter: bugReporter,
                operation: "read the folder scans' counts"
            ) {
                appHandle.import().feedFolderScanCounts()
            }
        }
    }
#endif

#if os(macOS)
    extension LatestStream where Value == BridgeSelectionActionProgress {
        /// How far a bulk action over an import list's selection has got,
        /// while it runs; a shot's holds `value` and nothing feeds it.
        public static func bulkActionProgress(holding value: Value? = nil)
            -> LatestStream
        {
            LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
                (value: BridgeImportFastValue) in
                if case .selectionActionProgress(let progress) = value {
                    progress
                }
                else {
                    nil
                }
            }
        }

        /// Fill with the next bulk action over `list`'s selection.
        public func feed(
            from list: any ImportListProtocol,
            bugReporter: BugReports
        ) -> LatestFeed {
            fed(
                bugReporter: bugReporter,
                operation: "read a bulk action's progress"
            ) { list.selectionActionProgress() }
        }
    }
#endif

extension LatestStream where Value == BridgeOpenProgress {
    /// How far an open of a library has come, while it runs a step; a
    /// preview's holds `value` and nothing feeds it.
    public static func openProgress(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) in
            if case .openProgress(let progress) = value {
                progress
            }
            else {
                nil
            }
        }
    }

    /// Fill with the steps of the open `opening` is handed to.
    public func feed(
        from opening: BridgeLibraryOpening,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a library open's steps"
        ) { opening.feedOpenSteps() }
    }
}

extension LatestStream where Value == SetupLine {
    /// How far a setup call has come, while it runs a step of its own or one
    /// coven runs setting storage up; a shot's holds `value` and nothing
    /// feeds it.
    public static func setupLines(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) -> SetupLine? in
            switch value {
            case .setupProgress(let progress):
                .step(progress)
            case .storageSetupProgress(let progress):
                .storage(progress)
            default:
                nil
            }
        }
    }

    /// Fill with the steps of the call `setup` is handed to.
    public func feed(
        from setup: BridgeLibrarySetup,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a setup call's steps"
        ) { setup.feedSetupSteps() }
    }
}

extension LatestStream where Value == BridgeBootstrapStep {
    /// The counted step a restore, join or reset runs, while it runs one; a
    /// preview's holds `value` and nothing feeds it.
    public static func bootstrapSteps(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) in
            if case .bootstrapStep(let step) = value {
                step
            }
            else {
                nil
            }
        }
    }

    /// Fill with the counted steps of the restore, join or reset `setup` is
    /// handed to.
    public func feed(
        from setup: BridgeLibrarySetup,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a setup's counted steps"
        ) { setup.feedSetupSteps() }
    }
}

extension LatestStream where Value == BridgeStorageSetupProgress {
    /// How far a storage setup has come, while it runs a step; a shot's
    /// holds `value` and nothing feeds it.
    public static func storageSetupProgress(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeStorageSetupProgress) in value
        }
    }

    /// Fill with the steps of the storage setup `setup` is handed to.
    public func feed(
        from setup: BridgeStorageSetupRun,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a storage setup's steps"
        ) { setup.feedSetupSteps() }
    }
}

extension LatestStream where Value == BridgeClosingProgress {
    /// The step a library's close runs, while it runs one; a shot's holds
    /// `value` and nothing feeds it.
    public static func closingSteps(holding value: Value? = nil)
        -> LatestStream
    {
        LatestStream(holding: value.map { [onlyKey: $0] } ?? [:]) {
            (value: BridgeFastValue) in
            if case .closingStep(let progress) = value {
                progress
            }
            else {
                nil
            }
        }
    }

    /// Fill with the steps of the close `closing` is handed to.
    public func feed(
        from closing: BridgeLibraryClosing,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read a library close's steps"
        ) { closing.feedClosingSteps() }
    }
}

extension LatestStream {
    /// The value of a stream that holds one, for the native view that draws
    /// it.
    public var only: LatestSource<Value> { source(for: onlyKey) }
}

extension LatestStream where Value == BridgeTrackBuffered {
    /// The parts of the playing track whose bytes this device holds, under
    /// its track id; a shot's holds `values` and nothing feeds it.
    public static func trackBuffered(holding values: [String: Value] = [:])
        -> LatestStream
    {
        LatestStream(holding: keyed(values)) {
            (value: BridgeTrackBuffered) in value
        }
    }

    /// Fill from core.
    public func feed(
        from appHandle: AppHandle,
        bugReporter: BugReports
    ) -> LatestFeed {
        fed(
            bugReporter: bugReporter,
            operation: "read the playing track's held bytes"
        ) {
            appHandle.playback().feedTrackBuffered()
        }
    }
}

/// One key of a fast stream, which a view hands to the native view that
/// draws it. Only `ValueFollowing` reads its values.
public struct LatestSource<Value: Sendable & Equatable>: Sendable {
    let stream: LatestStream<Value>
    let key: Data

    var latest: Value? { stream.latest(for: key) }

    /// Whether the key holds a value now, which says whether a line drawing
    /// it shows anything, never what.
    public var holdsValue: Bool { latest != nil }

    /// Whether `other` names the same key of the same stream.
    func isSame(as other: Self) -> Bool {
        stream === other.stream && key == other.key
    }
}

extension LatestSource: Equatable {
    /// Two sources are equal when they name the same key of the same stream.
    public static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.isSame(as: rhs)
    }
}

/// The native views following each key of one stream, each handed every new
/// value of its key on the main actor.
@MainActor
final class KeyRoutes<Value: Sendable> {
    struct Route: Hashable, Sendable {
        let key: Data
        let id: Int
    }

    private var byKey: [Data: [Int: (Value?) -> Void]] = [:]
    private var nextId = 0

    nonisolated init() {}

    func add(_ key: Data, _ hand: @escaping (Value?) -> Void) -> Route {
        let route = Route(key: key, id: nextId)
        nextId += 1
        byKey[key, default: [:]][route.id] = hand
        return route
    }

    func remove(_ route: Route) {
        byKey[route.key]?.removeValue(forKey: route.id)
        if byKey[route.key]?.isEmpty == true {
            byKey.removeValue(forKey: route.key)
        }
    }

    /// Hand `value` to the views following `key`.
    func hand(_ value: Value?, to key: Data) {
        for hand in Array((byKey[key] ?? [:]).values) {
            hand(value)
        }
    }

    /// Hand every following view nothing: the stream ended.
    func handEveryKeyNothing() {
        for hand in byKey.values.flatMap(\.values) {
            hand(nil)
        }
    }
}
