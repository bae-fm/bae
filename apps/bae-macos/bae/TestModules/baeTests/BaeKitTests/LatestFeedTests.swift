import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import MacComponents
import Observation
import Testing
import baeTestSupport

@testable import ShotsHarness

/// A stream a test feeds in place of core: a pull answers with the changes
/// or the failed reads the test queues.
private final class QueuedChangeStream: TransfersFastValueStream,
    @unchecked Sendable
{
    private let lock = NSLock()
    private var queued: [Result<[BridgeTransfersFastValueChange], any Error>] =
        []
    private var puller:
        CheckedContinuation<[BridgeTransfersFastValueChange], any Error>?

    init() {
        super.init(noHandle: TransfersFastValueStream.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a queued stream is made by init()")
    }

    /// Queue that `key` holds `value`, or went away for none.
    func push(_ key: Data, _ value: BridgeTransfersFastValue?) {
        answer(
            .success([BridgeTransfersFastValueChange(key: key, value: value)])
        )
    }

    /// Queue a failed read of the feed.
    func fail(_ error: any Error) {
        answer(.failure(error))
    }

    override func next() async throws -> [BridgeTransfersFastValueChange] {
        try await withCheckedThrowingContinuation { continuation in
            let ready: Result<[BridgeTransfersFastValueChange], any Error>? =
                lock.withLock {
                    if queued.isEmpty {
                        puller = continuation
                        return nil
                    }
                    return queued.removeFirst()
                }
            if let ready { continuation.resume(with: ready) }
        }
    }

    override func cancel() {
        let puller = lock.withLock {
            let puller = self.puller
            self.puller = nil
            return puller
        }
        puller?.resume(throwing: BridgeError.Cancelled)
    }

    private func answer(
        _ read: Result<[BridgeTransfersFastValueChange], any Error>
    ) {
        let puller = lock.withLock {
            let puller = self.puller
            self.puller = nil
            if puller == nil { queued.append(read) }
            return puller
        }
        puller?.resume(with: read)
    }
}

/// A handle-less `AppHandle` whose transfer lines' bars are `bars`.
private final class ActivityBarsHandle: AppHandle, @unchecked Sendable {
    let line: OwedAnswers
    let bars: FakeFastValueStream

    init() {
        line = OwedAnswers()
        bars = FakeFastValueStream(line: line)
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("an activity-bars handle is made by init()")
    }

    override func feedActivityBars() -> FastValueStream {
        bars
    }
}

/// A handle-less transfers area whose upload total and upload file shares are
/// `stream`.
private final class UploadTotalTransfers: BridgeTransfers, @unchecked Sendable {
    private let stream: QueuedChangeStream

    init(total stream: QueuedChangeStream) {
        self.stream = stream
        super.init(noHandle: BridgeTransfers.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("an upload-total area is made by init(total:)")
    }

    override func feedOutboxTransfers() -> BridgeOutboxFeeds {
        .streams(releases: QueuedChangeStream(), total: stream)
    }

    override func feedUploadFileShares() -> TransfersFastValueStream {
        stream
    }
}

/// A handle-less `AppHandle` whose transfers area feeds `stream`.
private final class UploadTotalHandle: AppHandle, @unchecked Sendable {
    let stream = QueuedChangeStream()

    init() {
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("an upload-total handle is made by init()")
    }

    override func transfers() -> BridgeTransfers {
        UploadTotalTransfers(total: stream)
    }
}

/// What a fed stream's failed reads handed on.
@MainActor
@Observable
private final class FailedReads {
    var count = 0
}

/// What a native view following the stream's key was handed, in order.
@MainActor
@Observable
private final class Shown {
    var values: [(BridgeUploadTransfer?, FastValueArrival)] = []
    var last: BridgeUploadTransfer? { values.last?.0 }
}

/// What a native view following a file's share was last handed.
@MainActor
@Observable
private final class ShownShare {
    var last: Double?
}

@MainActor
@Suite("LatestFeed")
struct LatestFeedTests {
    @Test(
        "a pulled value reaches the key's view as pushed, and a failed read reaches onError"
    )
    func pulledValuesAndFailuresAreHandedOn() async throws {
        let handle = UploadTotalHandle()
        let failed = FailedReads()
        let stream = LatestStream<BridgeUploadTransfer>.uploadTotal()
        let feeds = OutboxStore(uploadsPaused: false, filesBeingSent: stream)
            .feedTransfers(
                from: handle,
                bugReporter: .recording()
            ) {
                _ in failed.count += 1
            }
        let shown = Shown()
        let following = ValueFollowing<BridgeUploadTransfer> {
            shown.values.append(($0, $1))
        }
        following.follow(stream.only)
        #expect(shown.values.count == 1)
        #expect(shown.last == nil)

        let sending = BridgeUploadTransfer(bar: nil, throughputBps: 5)
        handle.stream.push(Data(), .uploadTotal(transfer: sending))
        try await Wait.until { shown.last == sending }
        #expect(shown.values.last?.1 == .pushed)

        handle.stream.fail(
            BridgeError.Diagnostic(category: .database, detail: "read failed")
        )
        try await Wait.until { failed.count == 1 }

        following.stop()
        for feed in feeds { feed.cancel() }
    }

    @Test(
        "a view that starts to follow a key shows what it holds at once, and nothing once it goes"
    )
    func aViewJoiningAKeyShowsItsValueAtOnce() async throws {
        let handle = UploadTotalHandle()
        let stream = LatestStream<BridgeUploadTransfer>.uploadTotal()
        let feeds = OutboxStore(uploadsPaused: false, filesBeingSent: stream)
            .feedTransfers(
                from: handle,
                bugReporter: .recording()
            ) {
                _ in
            }
        // A first view tells the test when the stream holds the value.
        let arrived = Shown()
        let first = ValueFollowing<BridgeUploadTransfer> {
            arrived.values.append(($0, $1))
        }
        first.follow(stream.only)
        let sending = BridgeUploadTransfer(bar: nil, throughputBps: 9)
        handle.stream.push(Data(), .uploadTotal(transfer: sending))
        try await Wait.until { arrived.last == sending }

        let shown = Shown()
        let following = ValueFollowing<BridgeUploadTransfer> {
            shown.values.append(($0, $1))
        }
        following.follow(stream.only)
        #expect(shown.last == sending)
        #expect(shown.values.last?.1 == .current)

        handle.stream.push(Data(), nil)
        try await Wait.until { shown.values.count == 2 }
        #expect(shown.last == nil)

        first.stop()
        following.stop()
        for feed in feeds { feed.cancel() }
    }

    @Test(
        "a pulled value of another kind is one reported bug, empties its key and leaves the feed running"
    )
    func aValueOfAnotherKindIsAReportedBug() async throws {
        let handle = UploadTotalHandle()
        let bugs = RecordingBugReporter()
        let stream = LatestStream<Double>.fileShares()
        let feed = stream.feedUploads(
            from: handle,
            bugReporter: BugReports(bugs)
        )
        let shown = ShownShare()
        let following = ValueFollowing<Double> { value, _ in
            shown.last = value
        }
        following.follow(stream.source(for: "file"))
        let key = Data("file".utf8)
        handle.stream.push(key, .fileShare(fraction: 0.25))
        try await Wait.until { shown.last == 0.25 }

        handle.stream.push(key, .exportPercent(percent: 3))
        try await Wait.until { shown.last == nil }

        handle.stream.push(key, .exportPercent(percent: 4))
        handle.stream.push(key, .fileShare(fraction: 0.5))
        try await Wait.until { shown.last == 0.5 }
        #expect(bugs.operations == ["read the upload file shares"])

        following.stop()
        feed.cancel()
    }

    @Test(
        "a value of another kind is also a failed read, on a feed that has failed reads"
    )
    func aValueOfAnotherKindIsAlsoAFailedRead() async throws {
        let handle = UploadTotalHandle()
        let bugs = RecordingBugReporter()
        let failed = FailedReads()
        let stream = LatestStream<BridgeUploadTransfer>.uploadTotal()
        let feeds = OutboxStore(uploadsPaused: false, filesBeingSent: stream)
            .feedTransfers(from: handle, bugReporter: BugReports(bugs)) { _ in
                failed.count += 1
            }

        handle.stream.push(Data(), .exportPercent(percent: 3))
        try await Wait.until { failed.count == 1 }
        #expect(bugs.operations == ["read the total upload transfer"])

        for feed in feeds { feed.cancel() }
    }

    /// Delivers `bar` as `line`'s value.
    private func deliver(
        _ line: BridgeActivityLine,
        _ bar: BridgeActivityBar,
        from handle: ActivityBarsHandle
    ) {
        handle.bars.deliver([
            BridgeFastValueChange(
                key: line.streamKey(),
                value: .activityBar(bar: bar)
            )
        ])
    }

    /// Delivers `line`'s bar and waits until the store has taken it, and with
    /// it everything delivered before.
    private func read(
        _ line: BridgeActivityLine,
        _ share: Double,
        from handle: ActivityBarsHandle,
        into store: SyncActivityStore
    ) async throws {
        let shown = ShownShare()
        let following = ValueFollowing<Double> { value, _ in shown.last = value
        }
        defer { following.stop() }
        following.follow(store.bar(line))
        deliver(line, .share(fraction: share), from: handle)
        try await Wait.until { shown.last == share }
    }

    @Test(
        "a line's failed bar read empties its bar and shows until that line is read again"
    )
    func aLinesFailedBarReadShowsUntilThatLineIsReadAgain() async throws {
        let handle = ActivityBarsHandle()
        let store = SyncActivityStore()
        let feed = store.feedBars(
            from: handle,
            bugReporter: .recording()
        )
        defer { feed.cancel() }
        let shown = ShownShare()
        let following = ValueFollowing<Double> { value, _ in shown.last = value
        }
        defer { following.stop() }
        following.follow(store.bar(.pins))
        try await read(.pins, 0.3, from: handle, into: store)

        deliver(
            .pins,
            .failed(
                error: .Diagnostic(category: .database, detail: "no bar")
            ),
            from: handle
        )
        try await Wait.until { store.error != nil }
        #expect(shown.last == nil)

        // The moving line has had no bar.
        try await read(.uploads, 0.1, from: handle, into: store)
        #expect(store.error != nil)

        try await read(.pins, 0.3, from: handle, into: store)
        #expect(store.error == nil)
    }

    @Test(
        "the Activity button's ring shows the share of the line it fills by"
    )
    func theRingShowsTheShareOfTheLineItFillsBy() async throws {
        let handle = ActivityBarsHandle()
        let store = SyncActivityStore()
        let feed = store.feedBars(from: handle, bugReporter: .recording())
        defer { feed.cancel() }
        let lines: [(BridgeRingLine, BridgeActivityLine, Double)] = [
            (.uploading, .uploads, 0.1),
            (.pinning, .pins, 0.2),
            (.movingToThisDevice, .movingToThisDevice, 0.3),
        ]
        for (_, bar, share) in lines {
            try await read(bar, share, from: handle, into: store)
        }
        for (line, _, share) in lines {
            guard
                case .followed(let source, turnsWithoutShare: true) =
                    store.share(of: .fills(line: line))
            else {
                Issue.record("\(line) follows no bar, or does not turn")
                continue
            }
            #expect(current(source) == share)
        }

        let metadata = BridgeActivityRing.fills(line: .downloadingMetadata)
        guard case .turning = store.share(of: metadata) else {
            Issue.record("metadata with no line yet turns")
            return
        }
        store.apply(
            metadata: BridgeMetadataActivity(
                batch: BridgeTransferBatch(done: 3, total: 12),
                share: 0.25,
                wait: nil
            )
        )
        guard case .fixed(0.25) = store.share(of: metadata) else {
            Issue.record("metadata shows its line's share")
            return
        }
        guard case .turning = store.share(of: .turns) else {
            Issue.record("what counts in no line turns")
            return
        }
    }

    @Test("the ring turns its arc after its line's bar fails to read")
    func theRingTurnsAfterItsLinesBarFailsToRead() async throws {
        let handle = ActivityBarsHandle()
        let store = SyncActivityStore()
        let feed = store.feedBars(from: handle, bugReporter: .recording())
        defer { feed.cancel() }
        try await read(.pins, 0.2, from: handle, into: store)
        let ring = ProgressRingNSView(color: .black)
        ring.show(store.share(of: .fills(line: .pinning)))
        defer { ring.stopFollowing() }
        let stroke = try #require(
            ring.layer?.sublayers?.last as? CAShapeLayer
        )
        #expect(stroke.strokeEnd == 0.2)
        #expect(stroke.animationKeys()?.contains("turn") != true)

        deliver(
            .pins,
            .failed(
                error: .Diagnostic(category: .database, detail: "no bar")
            ),
            from: handle
        )
        // The store records the failure as it hands the view no share.
        try await Wait.until { store.error != nil }
        #expect(stroke.animationKeys()?.contains("turn") == true)
        #expect(stroke.strokeEnd == 0.25)
    }

    /// What `source` holds now.
    private func current(_ source: LatestSource<Double>) -> Double? {
        let shown = ShownShare()
        let following = ValueFollowing<Double> { value, _ in shown.last = value
        }
        defer { following.stop() }
        following.follow(source)
        return shown.last
    }

    @Test("one line's new bar leaves another line's failure listed")
    func oneLinesNewBarLeavesAnotherLinesFailureListed() async throws {
        let handle = ActivityBarsHandle()
        let store = SyncActivityStore()
        let feed = store.feedBars(
            from: handle,
            bugReporter: .recording()
        )
        defer { feed.cancel() }
        let uploads = BridgeError.Diagnostic(
            category: .database,
            detail: "no uploads bar"
        )
        let pins = BridgeError.Diagnostic(
            category: .database,
            detail: "no pins bar"
        )
        deliver(.uploads, .failed(error: uploads), from: handle)
        deliver(.pins, .failed(error: pins), from: handle)

        try await read(.uploads, 0.2, from: handle, into: store)
        #expect(store.error == DisplayError(pins))

        try await read(.pins, 0.4, from: handle, into: store)
        #expect(store.error == nil)
    }

    @Test(
        "a failed pull of the Activity bars is a reported bug the panel doesn't list"
    )
    func aFailedPullOfTheBarsIsAReportedBug() async throws {
        let handle = ActivityBarsHandle()
        let store = SyncActivityStore()
        let bugs = RecordingBugReporter()
        let feed = store.feedBars(from: handle, bugReporter: BugReports(bugs))
        defer { feed.cancel() }

        // The feed has pulled once it has taken a bar.
        try await read(.uploads, 0.1, from: handle, into: store)

        handle.bars.fail(
            BridgeError.Diagnostic(
                category: .database,
                detail: "no file at /fixture/private.flac"
            )
        )
        // Settled once the feed pulls again, after it took the failure.
        try await Wait.until { handle.line.isSettled }
        #expect(bugs.operations == ["read the Activity transfer bars"])
        let detail = try #require(bugs.details.first)
        #expect(!detail.contains("/fixture/private.flac"))
        #expect(detail.contains("BridgeError"))
        #expect(store.error == nil)
    }
}
