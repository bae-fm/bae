import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import MacComponents
import Testing
import baeTestSupport

@testable import ShotsHarness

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

/// A line that the Activity button's ring fills by, and the share of its bar.
private struct RingLine {
    let filled: BridgeRingLine
    let bar: BridgeActivityLine
    let share: Double
}

extension LatestFeedTests {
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
        let lines = [
            RingLine(filled: .uploading, bar: .uploads, share: 0.1),
            RingLine(filled: .pinning, bar: .pins, share: 0.2),
            RingLine(
                filled: .movingToThisDevice,
                bar: .movingToThisDevice,
                share: 0.3
            ),
            RingLine(
                filled: .syncingChanges,
                bar: .syncingChanges,
                share: 0.4
            ),
        ]
        for line in lines {
            try await read(line.bar, line.share, from: handle, into: store)
        }
        for line in lines {
            guard
                case .followed(let source, turnsWithoutShare: true) =
                    store.share(of: .fills(line: line.filled))
            else {
                Issue.record("\(line.filled) follows no bar, or does not turn")
                continue
            }
            #expect(current(source) == line.share)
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

    @Test("a Syncing changes bar with nothing counted is read and holds none")
    func anUncountedBarIsReadAndHoldsNoShare() async throws {
        let handle = ActivityBarsHandle()
        let store = SyncActivityStore()
        let feed = store.feedBars(from: handle, bugReporter: .recording())
        defer { feed.cancel() }
        let shown = ShownShare()
        let following = ValueFollowing<Double> { value, _ in shown.last = value
        }
        defer { following.stop() }
        following.follow(store.bar(.syncingChanges))
        try await read(.syncingChanges, 0.3, from: handle, into: store)

        // Straight after a share, so the uncounted bar is what takes the share
        // away.
        deliver(.syncingChanges, .uncounted, from: handle)
        try await Wait.until { shown.last == nil }

        deliver(
            .syncingChanges,
            .failed(
                error: .Diagnostic(category: .database, detail: "no bar")
            ),
            from: handle
        )
        try await Wait.until { store.barFailed(.syncingChanges) }

        deliver(.syncingChanges, .uncounted, from: handle)
        try await Wait.until { !store.barFailed(.syncingChanges) }
        #expect(store.error == nil)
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
