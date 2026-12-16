import BaeKit
import BaeKitServices
import FakeCore
import XCTest

@testable import baeAppTestSupport

final class SearchTests: XCTestCase {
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
    private static let work = BridgeWorkSummary(
        workId: "twelve-windows",
        title: "Twelve Windows",
        composerNames: composerName,
        representativeCover: nil
    )

    @MainActor
    func testTappingSearchShowsTheFieldAboveTheGrid() async throws {
        let (_, screen) = try await libraryScreen()
        let search = try await screen.element(Self.searchButton)

        try await check(.openSearch, on: screen) {
            try search.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(Self.searchField))
        XCTAssertNotNil(screen.find(.button("Cancel")))
        XCTAssertNotNil(screen.find(Self.tile))
    }

    @MainActor
    func testTypingAnAlbumTitleShowsItsSearchResult() async throws {
        let (library, screen) = try await searchScreen()

        try await check(.searchForAlbum, on: screen) {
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

        try await check(.searchWithNoMatches, on: screen) {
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

        try await check(.searchAcrossSections, on: screen) {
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
    func testClearRestoresTheGridAndLeavesSearchOpen() async throws {
        let (_, screen) = try await searchScreen(typing: Self.absentQuery)
        let clear = try await screen.element(.button("Clear"))

        try await check(.clearSearch, on: screen) {
            try clear.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(Self.tile))
        XCTAssertNotNil(screen.find(Self.searchField))
        XCTAssertNil(screen.find(.button("Clear")))
        XCTAssertNil(screen.find(.text("No results for zzqx")))
    }

    @MainActor
    func testCancelClosesSearchAndRestoresTheGrid() async throws {
        let (_, screen) = try await searchScreen(typing: Self.absentQuery)
        let cancel = try await screen.element(.button("Cancel"))

        try await check(.cancelSearch, on: screen) {
            try cancel.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(Self.tile))
        XCTAssertNil(screen.find(Self.searchField))
        XCTAssertNil(screen.find(.button("Cancel")))

        try await screen.tap(Self.searchButton)
        try await screen.untilSettled()
        XCTAssertNotNil(screen.find(Self.tile))
        XCTAssertNil(screen.find(.button("Clear")))
    }

    @MainActor
    func testTappingAnAlbumResultOpensItsTracks() async throws {
        let (library, screen) = try await resultsScreen(query: Self.albumQuery)
        let result = try await screen.element(Self.albumResult)

        try await check(.openAlbumFromSearch, on: screen) {
            try result.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(.button(containing: "Track 1-01")))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "albumHead.setId" },
            [RecordedCall("albumHead.setId", FakeAlbumPage.twelveDiscsId)]
        )
    }

    @MainActor
    func testTappingAnArtistResultOpensTheArtistPage() async throws {
        let (library, screen) = try await resultsScreen(query: Self.sharedQuery)
        let result = try await screen.element(.button(starting: Self.artistName))

        try await check(.openArtistFromSearch, on: screen) {
            try result.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(.text(Self.artistName)))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "personHead.setId" },
            [RecordedCall("personHead.setId", Self.artistId)]
        )
    }

    @MainActor
    func testTappingATrackResultOpensItsAlbum() async throws {
        let full = FakeAlbumPage.twelveDiscs
        let short = FakeAlbumPage(
            album: full.album,
            release: full.release,
            trackGroups: [
                BridgeTrackGroup(
                    heading: nil,
                    tracks: Array(full.page.tracks.prefix(2)),
                    totalDuration: nil,
                    secondColumnStart: nil
                )
            ]
        )
        let (library, screen) = try await resultsScreen(query: Self.sharedQuery, albumPage: short)
        let track = FakeAlbumPage.twelveDiscsFirstTrack
        let result = try await screen.element(.button(containing: "Track 1-01"))

        try await check(.openTrackFromSearch, on: screen) {
            try result.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(.button("Album options")))
        XCTAssertNotNil(screen.find(.button(containing: "Track 1-01")))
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
        let (library, screen) = try await resultsScreen(query: Self.composerName)
        let result = try await screen.element(.button(starting: Self.composerName))

        try await check(.openComposerFromSearch, on: screen) {
            try result.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(.text(Self.composerName)))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "personHead.setId" },
            [RecordedCall("personHead.setId", Self.composerId)]
        )
    }

    @MainActor
    func testTappingAWorkResultOpensTheWorkPage() async throws {
        let (library, screen) = try await resultsScreen(query: Self.sharedQuery)
        let result = try await screen.element(.button(starting: Self.work.title))

        try await check(.openWorkFromSearch, on: screen) {
            try result.activate(menus: screen.menus)
        }

        XCTAssertNotNil(screen.find(HostedQuery(kind: .text, label: .starting(Self.work.title))))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "workHead.setId" },
            [RecordedCall("workHead.setId", Self.work.workId)]
        )
    }

    @MainActor
    private func check(
        _ interaction: Interaction,
        on screen: HostedScreen,
        file: StaticString = #filePath,
        line: UInt = #line,
        action: () async throws -> Void
    ) async throws {
        try await screen.untilSettled()
        let over = try await screen.counting(String(describing: interaction)) {
            try await action()
            try await screen.untilSettled()
            return WorkBudgets.overBudget(interaction, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"), file: file, line: line)
    }

    @MainActor
    private func libraryScreen(albumPage: FakeAlbumPage = .twelveDiscs) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let album = albumPage.album
        let found = BridgeSearchResults(
            albums: [
                BridgeAlbumSearchResult(
                    id: album.id,
                    title: album.title,
                    year: album.year,
                    artistLine: album.artistLine,
                    cover: album.cover
                )
            ],
            artists: [],
            tracks: [],
            composers: [],
            works: [],
            found: true,
            sectionCounts: BridgeSearchSectionCounts(
                albums: 1,
                artists: 0,
                tracks: 0,
                composers: 0,
                works: 0
            )
        )
        let empty = BridgeSearchResults(
            albums: [],
            artists: [],
            tracks: [],
            composers: [],
            works: [],
            found: false,
            sectionCounts: BridgeSearchSectionCounts(
                albums: 0,
                artists: 0,
                tracks: 0,
                composers: 0,
                works: 0
            )
        )
        let shared = BridgeSearchResults(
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
            works: [Self.work],
            found: true,
            sectionCounts: BridgeSearchSectionCounts(
                albums: 1,
                artists: 1,
                tracks: 1,
                composers: 1,
                works: 1
            )
        )
        let composer = BridgeSearchResults(
            albums: [],
            artists: [],
            tracks: [],
            composers: shared.composers,
            works: [],
            found: true,
            sectionCounts: BridgeSearchSectionCounts(
                albums: 0,
                artists: 0,
                tracks: 0,
                composers: 1,
                works: 0
            )
        )
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [albumPage.appearance],
                albumPages: [albumPage],
                searchResults: [
                    Self.albumQuery: found, Self.absentQuery: empty,
                    Self.sharedQuery: shared, Self.composerName: composer,
                ],
                people: FakePeopleState(persons: [
                    Self.personPage(id: Self.artistId, name: Self.artistName),
                    Self.personPage(id: Self.composerId, name: Self.composerName),
                ]),
                workPages: [
                    WorkPageValue(
                        work: Self.work,
                        parts: [],
                        releases: [],
                        tracks: [],
                        sections: BridgeWorkSections(
                            childWorkCount: 0,
                            releaseCount: 0,
                            trackCount: 0
                        )
                    )
                ]
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        return (library, screen)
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
            shownText: BridgePersonShownText(bio: nil, links: []),
            sections: []
        )
    }

    @MainActor
    private func searchScreen(typing query: String? = nil, albumPage: FakeAlbumPage = .twelveDiscs)
        async throws -> (FakeLibrary, HostedScreen)
    {
        let (library, screen) = try await libraryScreen(albumPage: albumPage)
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
    private func resultsScreen(query: String, albumPage: FakeAlbumPage = .twelveDiscs) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let (library, screen) = try await searchScreen(typing: query, albumPage: albumPage)
        screen.window.endEditing(true)
        try await screen.untilSettled()
        return (library, screen)
    }

    @MainActor
    private func searchCalls(_ library: FakeLibrary) -> [RecordedCall] {
        library.line.calls.all.filter { $0.name == "librarySearch.setQuery" }
    }
}
