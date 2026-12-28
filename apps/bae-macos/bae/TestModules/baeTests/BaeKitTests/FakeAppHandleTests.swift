import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// The fake core handle: its reads owe the state its test gives, in the
/// order the app made the reads.
@MainActor
@Suite("FakeAppHandle")
struct FakeAppHandleTests {
    private func snapshot() -> BridgeSyncStatusSnapshot {
        .fakeSynced()
    }

    @Test("a read owes nothing until the app makes it")
    func aReadNobodyMadeOwesNothing() {
        let handle = FakeAppHandle()

        handle.fakeSync.syncStatus.values.owe(snapshot())

        #expect(handle.line.owed == 0)
    }

    @Test(
        "reads come in the order the app made them, not the order the fake built them"
    )
    func readsComeInTheOrderTheAppMadeThem() async throws {
        let handle = FakeAppHandle()
        let indicator = BridgeSyncIndicator(
            ring: .turns,
            held: false,
            metadataWaiting: false,
            failure: nil,
            fullDisk: nil
        )
        handle.fakeSync.syncStatus.values.owe(snapshot())
        handle.fakeSync.syncIndicator.values.owe(indicator)

        // The app reads the indicator first, then the status.
        let first = handle.fakeSync.subscribeSyncIndicator()
        let second = handle.fakeSync.subscribeSyncStatus()
        let arrived = CallLog<String>()
        Task {
            do {
                _ = try await first.next()
                arrived.record("indicator")
            }
            catch { Issue.record(error) }
        }
        Task {
            do {
                _ = try await second.next()
                arrived.record("status")
            }
            catch { Issue.record(error) }
        }
        try await Wait.until { handle.line.owed == 2 }

        for count in 1...2 {
            #expect(handle.line.handOnNext())
            try await Wait.until { arrived.all.count == count }
        }

        #expect(arrived.all == ["indicator", "status"])
    }

    @Test("a suspending call waits for its turn and answers what the fake says")
    func aSuspendingCallWaitsForItsTurn() async throws {
        let handle = FakeAppHandle()
        let added = Task {
            try await handle.playback().addToQueue(trackIds: ["a", "missing"])
        }
        try await Wait.until { handle.line.owed == 1 }

        handle.line.handOnNext()

        #expect(try await added.value == 1)
        #expect(
            handle.line.calls.all == [
                RecordedCall("addToQueue", "[\"a\", \"missing\"]")
            ]
        )
    }

    @Test("the albums area answers the rows its test gives")
    func theAlbumsAreaAnswersItsRows() async throws {
        let handle = FakeAppHandle(albumRows: [])

        let read = handle.albums()
            .subscribeListView(
                list: .albumGrid(sort: [], groupByArtist: false),
                rows: BridgeRowsOnScreen(
                    first: 0,
                    last: 0,
                    keepsTopRow: false
                )
            )
        let pulled = Task { try await read.next() }
        try await Wait.until { handle.line.owed == 1 }
        #expect(handle.line.onTheirWay == 0)

        handle.line.handOnNext()
        let view = try await pulled.value
        try await read.cancel()

        #expect(view.start == 0)
    }

    @Test(
        "an album-place read fails when the grid fixture supplies artist rows"
    )
    func albumPlaceRejectsTheWrongGridRows() async throws {
        let handle = FakeAppHandle(
            albumRows: [],
            browseRows: { _ in .artists(rows: []) }
        )
        defer { handle.line.close() }
        let read = handle.albums()
            .subscribeAlbumPlace(
                sortCriteria: [],
                albumId: "album-1",
                groupByArtist: false,
                sectionId: nil
            )
        let pulled = Task { try await read.next() }
        try await Wait.until { handle.line.owed == 1 }
        #expect(handle.line.handOnNext())
        do {
            _ = try await pulled.value
            Issue.record("The grid answered with the wrong row type")
        }
        catch {
            #expect(String(describing: error).contains("wrong row type"))
        }
    }

    @Test("work and merge reads fail when the test omits the people fixture")
    func peopleReadsRequireAFixture() async throws {
        let handle = FakeAppHandle()
        defer { handle.line.close() }
        let people = handle.people()
        let work = people.subscribeWorkHead()

        try work.setId(id: "work-1")
        let pulled = Task { try await work.next() }
        try await Wait.until { handle.line.owed == 1 }
        #expect(handle.line.handOnNext())
        do {
            _ = try await pulled.value
            Issue.record("The work read answered with no people fixture")
        }
        catch {
            #expect(String(describing: error).contains("workHead(work-1)"))
        }
        do {
            _ = try people.subscribeListCount(
                list: .personMerge(personId: "person-1", text: "")
            )
            Issue.record("The merge count accepted a missing people fixture")
        }
        catch {
            #expect(String(describing: error).contains("personMerge(person-1,"))
        }
    }

    @Test("album place follows the requested ordering and artist section")
    func albumPlaceFollowsTheRequestedArtistSection() async throws {
        let shared = FakeAlbumPage.twelveDiscs.appearance
        let sort = [BridgeSortCriterion(field: .title, direction: .ascending)]
        let handle = FakeAppHandle(
            albumRows: [shared],
            browseRows: { list in
                if case .albumGrid(let criteria, true) = list, criteria == sort
                {
                    return .albums(rows: [shared, shared])
                }
                return .albums(rows: [shared])
            },
            albumSections: [
                .init(
                    id: "first",
                    title: "First",
                    image: nil,
                    firstPosition: 0,
                    albumCount: 1,
                    artistLines: [false]
                ),
                .init(
                    id: "second",
                    title: "Second",
                    image: nil,
                    firstPosition: 1,
                    albumCount: 1,
                    artistLines: [false]
                ),
            ]
        )
        defer { handle.line.close() }
        let read = handle.albums()
            .subscribeAlbumPlace(
                sortCriteria: sort,
                albumId: shared.album.id,
                groupByArtist: true,
                sectionId: "second"
            )
        let pulled = Task { try await read.next() }
        try await Wait.until { handle.line.owed == 1 }
        #expect(handle.line.handOnNext())
        #expect(
            try await pulled.value
                == BridgeAlbumPlace(position: 1, sectionId: "second")
        )
        try handle.line.checkForFailure()
    }
}
