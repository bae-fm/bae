import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Observation
import Testing

@testable import AlbumGrid
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

/// The places each follow took, by the follow's name, which a wait
/// observes.
@MainActor
@Observable
private final class Taken {
    var places: [String: [BridgeAlbumPlace?]] = [:]
}

/// The grid's follows of where core places an album's card share one of
/// core's reads for each request, so that each of core's answers reaches
/// every follow of the request at once.
@MainActor
@Suite("Where core places album cards")
struct AlbumPlaceReadsTests {
    private static let request = AlbumPlaceRequest(
        albumId: "album",
        sectionId: nil,
        sortCriteria: [],
        groupByArtist: false
    )
    private static let place = BridgeAlbumPlace(position: 7, sectionId: nil)

    /// Starts a follow named `name` of `request` in `reads`, which records
    /// each place it takes in `taken`.
    private func follow(
        _ name: String,
        in reads: AlbumPlaceReads,
        library: Library,
        taken: Taken
    ) -> Task<Void, Never> {
        Task {
            await reads.follow(
                Self.request,
                in: library,
                onPlace: { taken.places[name, default: []].append($0) },
                showError: { Issue.record($0) }
            )
        }
    }

    /// A library whose place reads answer `place`, counting each read it
    /// starts in `started`.
    private func library(counting started: Counter) -> Library {
        let place = Self.place
        return Library(albumPlaceReads: { _, _, _, _ in
            started.increment()
            return .fixed(place)
        })
    }

    @Test("Two follows of one request share one read and its answer")
    func twoFollowsShareOneRead() async throws {
        let started = Counter()
        let library = library(counting: started)
        let reads = AlbumPlaceReads()
        let taken = Taken()
        let follows = [
            follow("kept", in: reads, library: library, taken: taken),
            follow("open", in: reads, library: library, taken: taken),
        ]
        defer {
            for follow in follows { follow.cancel() }
        }
        try await Wait.until { taken.places.count == 2 }
        #expect(started.count == 1)
        #expect(taken.places["kept"] == [Self.place])
        #expect(taken.places["open"] == [Self.place])
    }

    @Test("A follow that joins a read takes the read's last answer at once")
    func aJoiningFollowTakesTheLastAnswer() async throws {
        let started = Counter()
        let library = library(counting: started)
        let reads = AlbumPlaceReads()
        let taken = Taken()
        let first = follow("kept", in: reads, library: library, taken: taken)
        defer { first.cancel() }
        try await Wait.until { taken.places["kept"] != nil }
        let second = follow("open", in: reads, library: library, taken: taken)
        defer { second.cancel() }
        try await Wait.until { taken.places["open"] != nil }
        #expect(started.count == 1)
        #expect(taken.places["open"] == [Self.place])
    }

    @Test("A follow after every follow of a request ended starts a new read")
    func aFollowAfterTheLastStartsANewRead() async throws {
        let started = Counter()
        let library = library(counting: started)
        let reads = AlbumPlaceReads()
        let taken = Taken()
        let first = follow("kept", in: reads, library: library, taken: taken)
        try await Wait.until { taken.places["kept"] != nil }
        first.cancel()
        await first.value
        let second = follow("open", in: reads, library: library, taken: taken)
        defer { second.cancel() }
        try await Wait.until { taken.places["open"] != nil }
        #expect(started.count == 2)
    }

    @Test("An ended follow leaves only the latest answer for its album")
    func anEndedFollowLeavesTheLatestAnswer() async throws {
        let library = library(counting: Counter())
        let places = AlbumGridPlaces(reads: AlbumPlaceReads())
        let follow = Task {
            await places.follow(Self.request, in: library) {
                Issue.record($0)
            }
        }
        try await Wait.until { places.answer(Self.request) != nil }
        follow.cancel()
        await follow.value

        #expect(places.answer(Self.request) == nil)
        let inGroup = AlbumPlaceRequest(
            albumId: Self.request.albumId,
            sectionId: "artist",
            sortCriteria: [],
            groupByArtist: false
        )
        #expect(places.place(inGroup) == .some(Self.place))
    }

    @Test("A list does not open until a layout pass measured the screen")
    func noOpeningBeforeTheScreenIsMeasured() throws {
        let drawn = AlbumGridSource(
            list: .preview(albums: []),
            sortCriteria: []
        )
        let next = AlbumGridSource(
            list: .preview(albums: []),
            sortCriteria: []
        )
        let lists = AlbumGridLists()
        lists.start(drawn)
        let change = try #require(lists.change(to: next))
        #expect(
            lists.opening(of: change, keeping: nil, open: nil, atTop: false)
                == nil
        )

        let screen = AlbumGridScreen(height: 700, rowHeight: 200, columns: 4)
        lists.measured(screen, drawing: drawn.list)
        let opening = lists.opening(
            of: change,
            keeping: nil,
            open: nil,
            atTop: false
        )
        #expect(opening?.screen == screen)
    }

    @Test("A follow that joins a read that failed gets the failure")
    func aJoiningFollowTakesTheLastFailure() async throws {
        let asked = Counter()
        let library = Library(albumPlaceReads: { _, _, _, _ in
            PulledValues(read: {
                if asked.increment() == 1 { throw PlaceReadFailure() }
                try await Task.neverAnswers()
            })
        })
        let reads = AlbumPlaceReads()
        let failed = Counter()
        let follows = { () -> Task<Void, Never> in
            Task {
                await reads.follow(
                    Self.request,
                    in: library,
                    onPlace: { _ in },
                    showError: { _ in failed.increment() }
                )
            }
        }
        let first = follows()
        defer { first.cancel() }
        try await Wait.until { failed.count == 1 }
        let second = follows()
        defer { second.cancel() }
        try await Wait.until { failed.count == 2 }
    }
}

private struct PlaceReadFailure: Error {}
