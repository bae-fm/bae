import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Observation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

// MARK: - Test helpers

private func makeBridgeReleaseSummary(
    id: String = "release-1",
    albumId: String = "album-1",
    media: [BridgeMediaCount] = PreviewData.media(.digital),
    storageActions: [BridgeReleaseStorageAction] = [],
    fileCount: Int64 = 0,
    totalSize: UInt64 = 0,
    cover: BridgeImageRef? = nil
) -> BridgeReleaseSummary {
    BridgeReleaseSummary(
        id: id,
        albumId: albumId,
        mediaTerms: PreviewData.releaseMediaTerms(media),
        storageActions: storageActions,
        fileCount: fileCount,
        totalSize: totalSize,
        cover: cover
    )
}

/// An album page as its four reads return it: never without a release, its
/// primary release first, showing the release at `shownReleaseIndex`.
func makeAlbumPage(
    albumId: String = "album-1",
    title: String = "Album Title",
    releases: [BridgeRelease] = [makeBridgeRelease()],
    shownReleaseIndex: Int = 0,
    rating: BridgeAlbumRating = .stars(mine: nil, raters: nil)
) -> AlbumPageValue {
    AlbumPageValue(
        head: BridgeAlbumHead(
            album: makeBridgeAlbum(
                id: albumId,
                title: title,
                primaryReleaseId: releases[0].id
            ),
            rating: rating
        ),
        choices: BridgeAlbumReleaseChoices(
            releases: releases.map {
                BridgeReleaseChoice(
                    id: $0.id,
                    name: $0.name,
                    holdsCurrentTrack: false
                )
            },
            shownReleaseIndex: UInt32(shownReleaseIndex),
            shownReleaseCanBecomePrimary: shownReleaseIndex > 0,
            showsReleaseChoices: releases.count > 1
        ),
        release: releases[shownReleaseIndex],
        trackList: BridgeAlbumTrackList(
            trackGroups: [],
            revealedPlace: nil
        )
    )
}

// MARK: - Release and album values

@Suite("ReleaseSummary")
struct ReleaseSummaryTests {
    @MainActor
    @Test("a summary from a list's row carries its fields")
    func fromListRow() {
        let summary = ReleaseSummary(
            from: makeBridgeReleaseSummary(
                totalSize: 200,
                cover: BridgeImageRef(
                    id: "release-1",
                    version: "2",
                    imageType: .cover
                )
            )
        )

        #expect(summary.totalSize == 200)
        #expect(
            summary.cover
                == BridgeImageRef(
                    id: "release-1",
                    version: "2",
                    imageType: .cover
                )
        )
    }

    @MainActor
    @Test("a release with no media has no media text")
    func aReleaseWithNoMediaHasNoMediaText() {
        let summary = ReleaseSummary(
            from: makeBridgeReleaseSummary(media: [])
        )

        #expect(
            summary.mediaText(reportingTo: BugReports(RecordingBugReporter()))
                == nil
        )
    }
}

@Suite("ReleaseDetail and AlbumDetail")
struct ReleaseDetailTests {
    @MainActor
    @Test("a detail carries its release's name and cover")
    func detailCarriesNameAndCover() {
        let detail = ReleaseDetail(
            bridge: makeBridgeRelease(
                displayName: "Deluxe Edition",
                cover: BridgeImageRef(
                    id: "release-1",
                    version: "7",
                    imageType: .cover
                )
            ),
            reportingTo: BugReports(RecordingBugReporter())
        )

        #expect(detail.displayName == "Deluxe Edition")
        #expect(detail.cover?.version == "7")
    }

    @MainActor
    @Test("an album detail carries who rated it")
    func albumDetailCarriesItsRating() {
        let rating = BridgeAlbumRating.stars(
            mine: .four,
            raters: [.you, .member(name: "Rowan", stars: .two)]
        )
        let detail = AlbumDetail(
            page: makeAlbumPage(rating: rating),
            reportingTo: BugReports(RecordingBugReporter())
        )

        #expect(detail.rating == rating)
    }

    @MainActor
    @Test("an album detail holds each release in album order and the one shown")
    func albumDetailHoldsItsReleases() {
        let detail = AlbumDetail(
            page: makeAlbumPage(
                releases: [
                    makeBridgeRelease(id: "r-1"),
                    makeBridgeRelease(id: "r-2", displayName: "Release Two"),
                ],
                shownReleaseIndex: 1
            ),
            reportingTo: BugReports(RecordingBugReporter())
        )

        #expect(detail.album.id == "album-1")
        #expect(detail.releases.map(\.id) == ["r-1", "r-2"])
        #expect(detail.shownRelease.displayName == "Release Two")
        #expect(detail.shownReleaseIndex == 1)
        #expect(detail.shownReleaseCanBecomePrimary)
        #expect(detail.showsReleaseChoices)
    }
}

// MARK: - Detail reads

/// A detail read the test drives: it records every id it is pointed at and
/// every read opened, and hands each read's `next` whatever the test emits
/// on it.
final class KeyedDetailFeed<Value: Sendable, Id: Hashable & Sendable>:
    @unchecked Sendable
{
    private struct Read {
        var pending: [Result<KeyedDetailDelivery<Value, Id>, any Error>] = []
        var waiter:
            CheckedContinuation<KeyedDetailDelivery<Value, Id>, any Error>?
        var cancelled = false
        var asks = 0
    }

    private struct State {
        var reads: [Read] = []
        var ids: [Id] = []
        var refused: Set<Id> = []
    }

    private let state = Recorded(State())

    var opened: Int { state.value.reads.count }
    var requested: [Id] { state.value.ids }

    func isCancelled(read index: Int) -> Bool {
        state.value.reads[index].cancelled
    }

    /// How many times read `index` has been asked for a value. The reader
    /// takes one value at a time and applies it before asking again, so an
    /// ask past a delivered value means that value has been handled, applied
    /// or not.
    func asks(read index: Int = 0) -> Int {
        state.value.reads[index].asks
    }

    /// Has each read throw when it is moved to `id`.
    func refuse(_ id: Id) {
        state.change { _ = $0.refused.insert(id) }
    }

    func query() -> KeyedDetailQuery<Value, Id> {
        let index = state.change {
            $0.reads.append(Read())
            return $0.reads.count - 1
        }
        return KeyedDetailQuery(
            setId: { [self] id in
                if state.value.refused.contains(id) {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "detail move failed"
                    )
                }
                state.change { $0.ids.append(id) }
            },
            values: PulledValues(
                read: { [self] in
                    try await withCheckedThrowingContinuation { continuation in
                        let ready:
                            Result<KeyedDetailDelivery<Value, Id>, any Error>? =
                                state.change {
                                    $0.reads[index].asks += 1
                                    if $0.reads[index].pending.isEmpty {
                                        $0.reads[index].waiter = continuation
                                        return nil
                                    }
                                    return $0.reads[index].pending.removeFirst()
                                }
                        if let ready { continuation.resume(with: ready) }
                    }
                },
                cancel: { [self] in
                    let waiter = state.change {
                        $0.reads[index].cancelled = true
                        let waiter = $0.reads[index].waiter
                        $0.reads[index].waiter = nil
                        return waiter
                    }
                    waiter?.resume(throwing: BridgeError.Cancelled)
                }
            )
        )
    }

    func emit(read index: Int = 0, id: Id, value: Value?) {
        deliver(
            read: index,
            .success(KeyedDetailDelivery(id: id, value: value))
        )
    }

    func emitError(read index: Int = 0) {
        deliver(
            read: index,
            .failure(
                BridgeError.Diagnostic(
                    category: .internal,
                    detail: "detail load failed"
                )
            )
        )
    }

    private func deliver(
        read index: Int,
        _ result: Result<KeyedDetailDelivery<Value, Id>, any Error>
    ) {
        let waiter:
            CheckedContinuation<KeyedDetailDelivery<Value, Id>, any Error>? =
                state.change {
                    if let waiter = $0.reads[index].waiter {
                        $0.reads[index].waiter = nil
                        return waiter
                    }
                    $0.reads[index].pending.append(result)
                    return nil
                }
        waiter?.resume(with: result)
    }
}

/// What a detail reader handed on: each value, and each failure.
@MainActor
@Observable
private final class DetailSink<Value: Sendable> {
    private(set) var values: [(id: String, value: Value?)] = []
    private(set) var errors: [String] = []

    func reader(
        _ open: @escaping () -> DetailQuery<Value>
    ) -> DetailReader<Value> {
        DetailReader(
            open: open,
            onValue: { [weak self] id, value in
                self?.values.append((id, value))
            },
            onError: { [weak self] id, _ in self?.errors.append(id) }
        )
    }
}

@Suite("DetailReader")
struct DetailReaderTests {
    @MainActor
    @Test("a read failure is handed on against the item shown")
    func failureIsHandedOn() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let reader = sink.reader { feed.query() }

        reader.show("release-1")
        feed.emitError()
        try await Wait.until { !sink.errors.isEmpty }

        #expect(sink.errors == ["release-1"])
        #expect(sink.values.isEmpty)
    }

    @MainActor
    @Test("a value after a read error is still delivered")
    func valueAfterErrorIsDelivered() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let reader = sink.reader { feed.query() }

        reader.show("release-1")
        feed.emitError()
        try await Wait.until { !sink.errors.isEmpty }
        feed.emit(id: "release-1", value: makeBridgeRelease())
        try await Wait.until { !sink.values.isEmpty }

        #expect(sink.values.map(\.id) == ["release-1"])
        #expect(sink.values.first?.value != nil)
    }

    @MainActor
    @Test("an absent item is delivered as absent, not as a failure")
    func absenceIsDelivered() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let reader = sink.reader { feed.query() }

        reader.show("release-1")
        feed.emit(id: "release-1", value: nil)
        try await Wait.until { !sink.values.isEmpty }

        #expect(sink.values.first?.id == "release-1")
        #expect(sink.values.first?.value == nil)
        #expect(sink.errors.isEmpty)
    }

    @MainActor
    @Test(
        "retry reads again on a fresh read and rejects the failed one's value"
    )
    func retryRejectsOldRead() async throws {
        let feed = DetailFeed<BridgeAlbumHead>()
        let sink = DetailSink<BridgeAlbumHead>()
        let reader = sink.reader { feed.query() }

        reader.show("album-1")
        feed.emitError()
        try await Wait.until { !sink.errors.isEmpty }

        reader.retry()
        try await Wait.until { feed.isCancelled(read: 0) }
        #expect(feed.opened == 2)
        feed.emit(
            read: 1,
            id: "album-1",
            value: makeAlbumPage(title: "Replacement Title").head
        )
        try await Wait.until { !sink.values.isEmpty }
        feed.emit(
            read: 0,
            id: "album-1",
            value: makeAlbumPage(title: "Old Title").head
        )
        // Read 0 was cancelled above and its loop has ended, so nothing will
        // ever take this value: the check below is final, not early.

        #expect(sink.values.map(\.value?.album.title) == ["Replacement Title"])

        reader.close()
        try await Wait.until { feed.isCancelled(read: 1) }
        #expect(feed.isCancelled(read: 1))
    }

    @MainActor
    @Test("showing another item moves the one read")
    func anotherItemMovesTheRead() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let reader = sink.reader { feed.query() }

        reader.show("release-1")
        reader.show("release-2")
        feed.emit(id: "release-1", value: makeBridgeRelease())
        feed.emit(id: "release-2", value: nil)
        // One ask on opening, one past each of the two values.
        try await Wait.until { feed.asks() >= 3 }

        #expect(feed.opened == 1)
        #expect(feed.requested == ["release-1", "release-2"])
        #expect(
            sink.values.map(\.id) == ["release-2"],
            "a value for the item no longer shown is not handed on"
        )
    }
}

extension DetailReaderTests {
    @MainActor
    @Test(
        "closing while the read moves to another item leaves nothing to wait for"
    )
    func closingReleasesAPendingRetarget() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let unanswered = UnansweredCount(includesInProcessTotal: false)
        let reader = sink.reader { feed.query(counting: unanswered) }
        reader.show("release-1")
        feed.emit(id: "release-1", value: makeBridgeRelease())
        try await Wait.until {
            !sink.values.isEmpty && unanswered.value == 0
        }

        reader.show("release-2")
        #expect(unanswered.value == 1)

        reader.close()
        try await Wait.until {
            feed.isCancelled(read: 0) && unanswered.value == 0
        }
        #expect(feed.opened == 1)
    }

    @MainActor
    @Test("a move before the first answer counts once")
    func aMoveBeforeTheFirstAnswerCountsOnce() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let unanswered = UnansweredCount(includesInProcessTotal: false)
        let reader = sink.reader { feed.query(counting: unanswered) }

        reader.show("release-1")
        reader.show("release-2")
        #expect(unanswered.value == 1)

        feed.emit(id: "release-1", value: makeBridgeRelease())
        // One ask on opening, one past the value.
        try await Wait.until { feed.asks() >= 2 }
        #expect(unanswered.value == 1)

        feed.emit(id: "release-2", value: nil)
        try await Wait.until { !sink.values.isEmpty }
        #expect(unanswered.value == 0)
    }

    @MainActor
    @Test("a failed move before the first answer leaves one answer to wait for")
    func aFailedMoveKeepsTheOneFirstAnswer() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let unanswered = UnansweredCount(includesInProcessTotal: false)
        let reader = sink.reader { feed.query(counting: unanswered) }
        feed.refuse("release-2")

        reader.show("release-1")
        reader.show("release-2")
        reader.show("release-3")
        #expect(sink.errors == ["release-2"])
        #expect(unanswered.value == 1)

        feed.emit(id: "release-3", value: nil)
        try await Wait.until { !sink.values.isEmpty }
        #expect(unanswered.value == 0)
    }

    @MainActor
    @Test("after a failed move, the old item's value ends the wait")
    func theOldItemsValueEndsTheWaitAfterAFailedMove() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let unanswered = UnansweredCount(includesInProcessTotal: false)
        let reader = sink.reader { feed.query(counting: unanswered) }
        feed.refuse("release-2")

        reader.show("release-1")
        reader.show("release-2")
        feed.emit(id: "release-1", value: makeBridgeRelease())
        // One ask on opening, one past the value.
        try await Wait.until { feed.asks() >= 2 }

        #expect(unanswered.value == 0)
    }

    @MainActor
    @Test("a move to the item the read is on waits for nothing")
    func aMoveBackAfterAFailedMoveWaitsForNothing() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let unanswered = UnansweredCount(includesInProcessTotal: false)
        let reader = sink.reader { feed.query(counting: unanswered) }
        feed.refuse("release-2")
        reader.show("release-1")
        feed.emit(id: "release-1", value: makeBridgeRelease())
        try await Wait.until {
            !sink.values.isEmpty && unanswered.value == 0
        }

        reader.show("release-2")
        reader.show("release-1")

        #expect(unanswered.value == 0)
    }

    @MainActor
    @Test("a moved read's first answer can be the shown item's")
    func theFirstAnswerCanBeTheShownItems() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let unanswered = UnansweredCount(includesInProcessTotal: false)
        let reader = sink.reader { feed.query(counting: unanswered) }

        reader.show("release-1")
        reader.show("release-2")
        feed.emit(id: "release-2", value: nil)
        try await Wait.until { !sink.values.isEmpty }

        #expect(unanswered.value == 0)
    }

    @MainActor
    @Test(
        "closing a read moved before its first answer leaves nothing to wait for"
    )
    func closingBeforeTheFirstAnswerLeavesNothing() async throws {
        let feed = DetailFeed<BridgeRelease>()
        let sink = DetailSink<BridgeRelease>()
        let unanswered = UnansweredCount(includesInProcessTotal: false)
        let reader = sink.reader { feed.query(counting: unanswered) }

        reader.show("release-1")
        reader.show("release-2")
        reader.close()

        try await Wait.until {
            feed.isCancelled(read: 0) && unanswered.value == 0
        }
    }
}

extension KeyedDetailFeed {
    /// A read of this feed whose waits count in `count`.
    func query(
        counting count: UnansweredCount
    ) -> KeyedDetailQuery<Value, Id> {
        let query = query()
        return KeyedDetailQuery(
            setId: query.setId,
            values: PulledValues(query.values, unanswered: count)
        )
    }
}

/// A feed of a read whose items are named by text ids.
typealias DetailFeed<Value: Sendable> = KeyedDetailFeed<Value, String>
