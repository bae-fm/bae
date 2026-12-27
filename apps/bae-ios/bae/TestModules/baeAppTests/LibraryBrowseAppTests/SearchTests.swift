import BaeKit
import FakeCore
import SwiftUI
import UIKit
import XCTest

@testable import IosComponents
@testable import IosLibrary
@testable import ShotsHarness
@testable import baeAppTestSupport

final class SearchTests: HostedTestCase {
    private static let tile = HostedQuery.button("Twelve Discs, Wilder Fenn")
    private static let searchField = HostedQuery.field("Search")
    private static let searchButton = HostedQuery.any(
        containing: "Search albums, tracks, composers, and works"
    )
    private static let albumQuery = "Twelve Disc"
    private static let sharedQuery = "Twelve"
    private static let absentQuery = "zzqx"
    private static let albumResult = HostedQuery.button(containing: "Twelve Discs, Wilder Fenn")
    private static let artistName = "Twelve Pines Ensemble"
    private static let artistId = "twelve-pines"
    private static let composerName = "Twelve Fields"
    private static let composerId = "twelve-fields"
    private static let trackTitle = "Track 12-13"
    private static let work = BridgeWorkSummary(
        workId: "twelve-windows",
        title: "Twelve Windows",
        composerNames: composerName,
        representativeCover: nil
    )

    @MainActor
    func testTappingSearchFocusesTheFieldAboveTheGrid() async throws {
        let (_, screen) = try await libraryScreen()
        let search = try await screen.element(Self.searchButton)

        try await screen.checkWork(.openSearch) {
            try await screen.activate(search)
        }

        let field = try XCTUnwrap(screen.find(Self.searchField))
        let midpoint = CGPoint(x: field.frame.midX, y: field.frame.midY)
        XCTAssertTrue(
            screen.views(of: UITextField.self)
                .contains {
                    $0.isFirstResponder
                        && UIAccessibility.convertToScreenCoordinates($0.bounds, in: $0)
                            .contains(midpoint)
                },
            "Search did not take the keyboard."
        )
        XCTAssertNil(screen.find(.image("Search")))
        XCTAssertNotNil(screen.find(.button("Cancel")))
        XCTAssertNotNil(screen.find(Self.tile))
    }

    @MainActor
    func testTypingAnAlbumTitleShowsItsSearchResult() async throws {
        let (library, screen) = try await searchScreen()

        try await screen.checkWork(.searchForAlbum, setupIsSettled: true) {
            try await screen.type(Self.albumQuery, into: Self.searchField)
        }

        XCTAssertNotNil(screen.find(.text("Albums")))
        XCTAssertNotNil(screen.find(Self.albumResult))
        XCTAssertNil(screen.find(Self.tile))
        XCTAssertEqual(
            searchCalls(library),
            [RecordedCall("librarySearch.setQuery", Self.albumQuery)]
        )
    }

    @MainActor
    func testTypingTextThatMatchesNothingShowsNoResults() async throws {
        let (library, screen) = try await searchScreen()

        try await screen.checkWork(.searchWithNoMatches, setupIsSettled: true) {
            try await screen.type(Self.absentQuery, into: Self.searchField)
        }

        XCTAssertNotNil(screen.find(.text("No results for zzqx")))
        XCTAssertNotNil(screen.find(.button("Clear")))
        XCTAssertEqual(
            searchCalls(library),
            [RecordedCall("librarySearch.setQuery", Self.absentQuery)]
        )
    }

    @MainActor
    func testTypingAQueryShowsTheFiveSectionsInOrder() async throws {
        let (library, screen) = try await searchScreen()

        try await screen.checkWork(.searchAcrossSections, setupIsSettled: true) {
            try await screen.type(Self.sharedQuery, into: Self.searchField)
        }

        let expectedRows = [
            Self.albumResult, .button(starting: Self.artistName), .button(containing: "Track 1-01"),
            .button(starting: Self.composerName), .button(starting: Self.work.title),
        ]
        let rows = screen.elements.compactMap { element in
            expectedRows.firstIndex { $0.matches(element) }
        }
        XCTAssertEqual(rows, Array(expectedRows.indices))
        XCTAssertEqual(
            searchCalls(library),
            [RecordedCall("librarySearch.setQuery", Self.sharedQuery)]
        )
    }

    @MainActor
    func testChangingTheQueryKeepsThePreviousResultsUntilTheReplacementArrives() async throws {
        let (library, screen) = try await searchScreen(typing: Self.albumQuery)
        let request = RecordedCall("librarySearch.setQuery", Self.absentQuery)

        try await screen.checkWork(.replaceSearchQuery, setupIsSettled: true) {
            try await screen.replaceText(in: Self.searchField, with: Self.absentQuery)
            try await Wait.until { searchCalls(library).last == request }
            try await screen.untilSettled(handingOnAnswers: false)
            XCTAssertNotNil(screen.find(.text("Albums")))
            XCTAssertNotNil(screen.find(Self.albumResult))
            XCTAssertNil(screen.find(.text("No results for zzqx")))
        }

        XCTAssertNotNil(screen.find(.text("No results for zzqx")))
        XCTAssertNil(screen.find(Self.albumResult))
    }

    @MainActor
    func testClearRestoresTheGridAndLeavesSearchOpen() async throws {
        let (library, screen) = try await searchScreen(typing: Self.absentQuery)
        let before = library.line.calls.all.count

        try await screen.checkWork(.clearSearch, activating: .button("Clear"), setupIsSettled: true)

        XCTAssertNotNil(screen.find(Self.tile))
        XCTAssertNotNil(screen.find(Self.searchField))
        XCTAssertNil(screen.find(.button("Clear")))
        XCTAssertNil(screen.find(.text("No results for zzqx")))
        assertSearchCancelled(in: library, since: before)
    }

    @MainActor
    func testCancelClosesSearchAndRestoresTheGrid() async throws {
        let (library, screen) = try await searchScreen(typing: Self.absentQuery)
        let before = library.line.calls.all.count

        try await screen.checkWork(
            .cancelSearch,
            activating: .button("Cancel"),
            setupIsSettled: true
        )

        XCTAssertNotNil(screen.find(Self.tile))
        XCTAssertNil(screen.find(Self.searchField))
        XCTAssertNil(screen.find(.button("Cancel")))
        assertSearchCancelled(in: library, since: before)

        try await screen.tap(Self.searchButton)
        try await screen.untilSettled()
        XCTAssertNotNil(screen.find(Self.tile))
        XCTAssertNil(screen.find(.button("Clear")))
    }

    @MainActor
    func testTappingAnAlbumResultOpensItsTracks() async throws {
        let (library, screen) = try await resultsScreen(query: Self.albumQuery)
        let result = try await screen.element(Self.albumResult)

        try await screen.checkWork(.openAlbumFromSearch) {
            try await screen.activate(result)
        }

        XCTAssertNotNil(screen.find(.button(containing: "Track 1-01")))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "albumHead.setId" },
            [RecordedCall("albumHead.setId", FakeAlbumPage.twelveDiscsId)]
        )
    }

    @MainActor
    func testTappingAnArtistResultOpensTheArtistPage() async throws {
        try await checkPersonResult(
            .openArtistFromSearch,
            query: Self.sharedQuery,
            name: Self.artistName,
            id: Self.artistId
        )
    }

    @MainActor
    func testTappingATrackResultScrollsItsAlbumToTheTrack() async throws {
        let track = try Self.searchTrack.get()
        let (library, screen) = try await resultsScreen(query: Self.trackTitle)
        let query = HostedQuery.button(containing: Self.trackTitle)
        let result = try await screen.element(query)

        try await screen.checkWork(.openTrackFromSearch) {
            try await screen.activate(result)
        }

        XCTAssertNotNil(screen.find(.button("Album options")))
        let shown = try XCTUnwrap(screen.find(query))
        let center = CGPoint(x: shown.frame.midX, y: shown.frame.midY)
        XCTAssertTrue(
            screen.views(of: UIScrollView.self)
                .contains { scroll in
                    scroll.contentOffset.y > 0
                        && UIAccessibility.convertToScreenCoordinates(scroll.bounds, in: scroll)
                            .contains(center)
                },
            "The selected track is outside the album's visible scroll area."
        )
        let request = BridgeAlbumDetailRequest(
            albumId: track.display.albumId,
            chosenReleaseId: track.display.releaseId,
            trackId: nil
        )
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "albumTrackList.setId" },
            [RecordedCall("albumTrackList.setId", "\(request)")]
        )
    }

    @MainActor
    func testTappingAComposerResultOpensTheComposerPage() async throws {
        try await checkPersonResult(
            .openComposerFromSearch,
            query: Self.composerName,
            name: Self.composerName,
            id: Self.composerId
        )
    }

    @MainActor
    private func checkPersonResult(
        _ interaction: Interaction,
        query: String,
        name: String,
        id: String,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        let (library, screen) = try await resultsScreen(query: query)
        let result = try await screen.element(.button(starting: name), file: file, line: line)

        try await screen.checkWork(interaction, file: file, line: line) {
            try await screen.activate(result)
        }

        XCTAssertNotNil(screen.find(.text(name)), file: file, line: line)
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "personHead.setId" },
            [RecordedCall("personHead.setId", id)],
            file: file,
            line: line
        )
    }

    @MainActor
    func testTappingAWorkResultOpensTheWorkPage() async throws {
        let (library, screen) = try await resultsScreen(query: Self.sharedQuery)
        let result = try await screen.element(.button(starting: Self.work.title))

        try await screen.checkWork(.openWorkFromSearch) {
            try await screen.activate(result)
        }

        XCTAssertNotNil(screen.find(HostedQuery(kind: .text, label: .starting(Self.work.title))))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "workHead.setId" },
            [RecordedCall("workHead.setId", Self.work.workId)]
        )
    }

    @MainActor
    private func searchCalls(_ library: FakeLibrary) -> [RecordedCall] {
        library.line.calls.all.filter { $0.name == "librarySearch.setQuery" }
    }

    @MainActor
    private func assertSearchCancelled(
        in library: FakeLibrary,
        since before: Int,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let cancels = library.line.calls.all.dropFirst(before)
            .filter { $0.name == "LibrarySearchSubscription.cancel" }
        XCTAssertFalse(
            cancels.isEmpty,
            "The screen did not cancel the search subscription",
            file: file,
            line: line
        )
    }
}

extension SearchTests {
    @MainActor
    private func libraryScreen() async throws -> (FakeLibrary, HostedScreen) {
        let albumPage = FakeAlbumPage.twelveDiscs
        let album = albumPage.album
        let found = Self.results(
            albums: [
                BridgeAlbumSearchResult(
                    id: album.id,
                    title: album.title,
                    year: album.year,
                    artistLine: album.artistLine,
                    cover: album.cover
                )
            ]
        )
        let shared = Self.results(
            albums: found.albums,
            artists: [
                BridgeArtistSummary(
                    personId: Self.artistId,
                    name: Self.artistName,
                    countLine: BridgeCountLabel(key: "core.library.album_count", count: 1),
                    image: nil
                )
            ],
            tracks: [FakeAlbumPage.twelveDiscsFirstTrack],
            composers: [
                BridgeComposerSummary(
                    personId: Self.composerId,
                    name: Self.composerName,
                    countLine: BridgeCountLabel(key: "core.library.work_count", count: 1),
                    image: nil
                )
            ],
            works: [Self.work]
        )
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [albumPage.appearance],
                albumPages: [albumPage],
                searchResults: [
                    Self.albumQuery: found, Self.absentQuery: Self.results(),
                    Self.sharedQuery: shared,
                    Self.composerName: Self.results(composers: shared.composers),
                    Self.trackTitle: Self.results(tracks: [try Self.searchTrack.get()]),
                ],
                people: FakePeopleState(
                    persons: [
                        Self.personPage(id: Self.artistId, name: Self.artistName),
                        Self.personPage(id: Self.composerId, name: Self.composerName),
                    ],
                    works: [FakeWorkPage(work: Self.work)]
                )
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        return (library, screen)
    }

    private static func results(
        albums: [BridgeAlbumSearchResult] = [],
        artists: [BridgeArtistSummary] = [],
        tracks: [BridgeListedTrack] = [],
        composers: [BridgeComposerSummary] = [],
        works: [BridgeWorkSummary] = []
    ) -> BridgeSearchResults {
        BridgeSearchResults(
            albums: albums,
            artists: artists,
            tracks: tracks.map { BridgeTrackRow(track: $0, current: nil) },
            composers: composers,
            works: works,
            found:
                !(albums.isEmpty && artists.isEmpty && tracks.isEmpty && composers.isEmpty
                && works.isEmpty),
            sectionCounts: BridgeSearchSectionCounts(
                albums: UInt64(albums.count),
                artists: UInt64(artists.count),
                tracks: UInt64(tracks.count),
                composers: UInt64(composers.count),
                works: UInt64(works.count)
            )
        )
    }

    private static let searchTrack = Result<BridgeListedTrack, any Error> {
        let page = FakeAlbumPage.twelveDiscs
        let track = try XCTUnwrap(page.page.tracks.first { $0.title == trackTitle })
        return BridgeListedTrack(
            trackId: track.id,
            display: BridgeTrackDisplay(
                title: track.title,
                artistLine: page.album.artistLine,
                albumId: page.album.id,
                releaseId: page.release.id,
                albumTitle: page.album.title,
                coverImage: page.release.cover
            ),
            durationClock: track.durationClock,
            durationMs: 200_000,
            rating: track.rating
        )
    }

    private static func personPage(id: String, name: String) -> FakePerson {
        FakePerson(
            head: BridgePersonHead(
                personId: id,
                name: name,
                picture: nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: []
            ),
            shownText: BridgePersonShownText(bio: nil, links: [], discogsPage: nil)
        )
    }

    @MainActor
    private func searchScreen(typing query: String? = nil)
        async throws -> (FakeLibrary, HostedScreen)
    {
        let (library, screen) = try await libraryScreen()
        try await screen.tap(Self.searchButton)
        try await screen.untilSettled()
        if let query {
            try await screen.type(query, into: Self.searchField)
            try await screen.untilSettled()
        }
        return (library, screen)
    }

    /// Shows the results with the keyboard dismissed before the result tap.
    @MainActor
    private func resultsScreen(query: String) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let (library, screen) = try await searchScreen(typing: query)
        screen.window.endEditing(true)
        try await screen.untilSettled()
        return (library, screen)
    }
}

extension SearchTests {
    /// SwiftUI runs a view's `onChange` a few times in one display frame and
    /// drops the later changes. The keyboard's work on each letter takes long
    /// enough that few share a frame, so the test sets the search's text.
    @MainActor
    func testEachLetterTypedAtOnceReachesTheSearch() async throws {
        let text = String(repeating: "abcdefghijklmnopqrstuvwxyz", count: 2)
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                searchResults: Dictionary(
                    uniqueKeysWithValues: text.indices.map {
                        (String(text[...$0]), Self.results())
                    }
                )
            )
        )
        let search = IosLibrarySearch(isOpen: true)
        let screen = try await HostedScreen.fakeSheet(
            SearchResultsAlone(search: search),
            in: library,
            for: self
        )
        try await screen.untilSettled()

        for letter in text {
            search.text.append(letter)
            screen.turnRunLoop()
            // Lets the task that the results start on appearing run.
            await Task.yield()
        }
        try await screen.untilSettled()

        XCTAssertEqual(
            searchCalls(library).last,
            RecordedCall("librarySearch.setQuery", text)
        )
    }
}

/// Search's results under a text the test sets, shown as the library screen
/// shows them, with no field or grid around them.
private struct SearchResultsAlone: View {
    let search: IosLibrarySearch

    var body: some View {
        VStack {
            if !search.text.isEmpty {
                IosSearchResults(field: search)
            }
        }
    }
}

/// What a live resize does to Search.
extension SearchTests {
    /// The notice fills the screen under the search field by layout, so a
    /// live resize runs no view's body and keeps the notice centred.
    @MainActor
    func testResizingNoResultsRunsNoBody() async throws {
        let notice = HostedQuery.text("No results for zzqx")
        // The phone's keyboard stays where it is as the window shortens.
        let (_, screen) = try await resultsScreen(query: Self.absentQuery)
        let before = try await screen.element(notice).frame
        let shown = screen.window.safeAreaLayoutGuide
        let height = shown.layoutFrame.height

        let bodies = screen.bodiesWhileShortening()

        XCTAssertEqual(bodies, [:], "a resize ran these bodies")
        let after = try XCTUnwrap(screen.find(notice)).frame
        XCTAssertEqual(
            before.midY - after.midY,
            (height - shown.layoutFrame.height) / 2,
            accuracy: 1,
            "the notice stays centred in the shorter screen"
        )
    }
}
