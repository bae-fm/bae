import BaeKit
import FakeCore
import IosLibrary
import XCTest

@testable import baeAppTestSupport

/// The library's grid, lists and menus.
final class LibraryScreenTests: HostedTestCase {
    private static let twelveDiscsTile = HostedQuery.button("Twelve Discs, Wilder Fenn")
    private static let firstTrack = HostedQuery.button(containing: "Track 1-01")
    private static let artist = BridgeArtistSummary(
        personId: "wilder-fenn",
        name: "Wilder Fenn",
        countLine: BridgeCountLabel(key: "core.library.album_count", count: 2),
        image: nil
    )
    private static let composer = BridgeComposerSummary(
        personId: "bevan-sellick",
        name: "Bevan Sellick",
        countLine: BridgeCountLabel(key: "core.library.work_count", count: 2),
        image: nil
    )

    @MainActor
    func testBackFromAnAlbumReturnsToTheGrid() async throws {
        let screen = try await openAlbum()
        let back = try await screen.element(.button("Albums"))
        try await screen.checkWork(.closeAlbumByBackButton) {
            try await screen.activate(back)
        }
        XCTAssertNotNil(screen.find(Self.twelveDiscsTile))
        XCTAssertNil(screen.find(Self.firstTrack))
    }

    /// A swipe from the leading edge that ends most of the way across goes
    /// back to the grid.
    @MainActor
    func testASwipeFromTheEdgeClosesAnAlbum() async throws {
        let screen = try await openAlbum()
        try await screen.checkWork(.closeAlbumBySwipe) {
            try await screen.swipeBack(screen.window.bounds.width * 0.9)
        }
        XCTAssertNotNil(screen.find(Self.twelveDiscsTile))
        XCTAssertNil(screen.find(Self.firstTrack))
    }

    /// The grid fits its read's window to the scroll view's height in a
    /// geometry callback, so a live resize runs no view's body.
    @MainActor
    func testResizingTheGridRunsNoBody() async throws {
        let (_, screen) = try await browseScreen()

        let bodies = screen.bodiesWhileShortening(steps: 10)

        XCTAssertEqual(bodies, [:], "a resize ran these bodies")
        XCTAssertNotNil(screen.find(Self.twelveDiscsTile))
    }

    @MainActor
    func testChoosingArtistsShowsArtistRows() async throws {
        let (library, screen) = try await browseScreen()
        let albums = BridgeAlbumsList.albumGrid(
            sort: [.init(field: .dateAdded, direction: .descending)],
            groupByArtist: false
        )
        XCTAssertEqual(
            library.line.calls.all.first { $0.name == "subscribeListView" },
            RecordedCall("subscribeListView", "\(albums), 0, 0")
        )
        try await screen.tap(.button("Albums"))
        try await screen.checkWork(.showArtists, activating: .button("Artists"))
        XCTAssertNotNil(screen.find(.button(containing: "Wilder Fenn, 2 albums")))
        XCTAssertNil(screen.find(Self.twelveDiscsTile))
        assertList(.artists(sort: [.init(field: .name, direction: .ascending)]), in: library)
    }

    @MainActor
    func testChoosingComposersShowsComposerRows() async throws {
        let (library, screen) = try await browseScreen()
        try await screen.tap(.button("Albums"))
        try await screen.checkWork(.showComposers, activating: .button("Composers"))
        XCTAssertNotNil(screen.find(.button(containing: "Bevan Sellick, 2 works")))
        XCTAssertNil(screen.find(Self.twelveDiscsTile))
        assertList(.composers(sort: [.init(field: .name, direction: .ascending)]), in: library)
    }

    @MainActor
    func testChoosingAlbumsReturnsToTheGrid() async throws {
        let (library, screen) = try await browseScreen(
            on: .artists,
            showing: .button(starting: "Wilder Fenn")
        )
        try await screen.tap(.button("Artists"))
        try await screen.checkWork(.showAlbums, activating: .button("Albums"))
        XCTAssertNotNil(screen.find(Self.twelveDiscsTile))
        XCTAssertNil(screen.find(.button(starting: "Wilder Fenn")))
        assertList(
            .albumGrid(
                sort: [.init(field: .dateAdded, direction: .descending)],
                groupByArtist: false
            ),
            in: library
        )
    }

    @MainActor
    func testGroupingAlbumsShowsAnArtistHeadingAboveTheAlbum() async throws {
        let (library, screen) = try await browseScreen()
        try await screen.tap(.button("More"))
        try await screen.checkWork(.groupAlbumsByArtist, activating: .button("Group by artist"))
        XCTAssertNotNil(screen.find(.button("Wilder Fenn")))
        XCTAssertNotNil(screen.find(.button("Twelve Discs, 2001")))
        XCTAssertNil(screen.find(Self.twelveDiscsTile))
        assertList(
            .albumGrid(
                sort: [.init(field: .dateAdded, direction: .descending)],
                groupByArtist: true
            ),
            in: library
        )
    }

    @MainActor
    func testTurningOffGroupingRestoresTheFlatGrid() async throws {
        let (library, screen) = try await browseScreen()
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Group by artist"))
        try await screen.untilSettled()
        try await screen.tap(.button("More"))
        try await screen.checkWork(.ungroupAlbums, activating: .button("Group by artist"))
        XCTAssertNotNil(screen.find(Self.twelveDiscsTile))
        XCTAssertNil(screen.find(.button("Wilder Fenn")))
        assertList(
            .albumGrid(
                sort: [.init(field: .dateAdded, direction: .descending)],
                groupByArtist: false
            ),
            in: library
        )
    }

    @MainActor
    func testShuffleLibraryShowsThePlayingTrack() async throws {
        let album = FakeAlbumPage.twelveDiscs
        let track = FakeAlbumPage.twelveDiscsFirstTrack
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [album.appearance],
                albumPages: [album],
                playAnswer: .fakePlaying(
                    BridgeNowPlayingTrack(
                        track: BridgePlayingTrack(
                            trackId: track.trackId,
                            durationMs: track.durationMs
                        ),
                        display: .library(track: track)
                    )
                )
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        try await screen.tap(.button("More"))
        try await screen.checkWork(.shuffleLibrary, activating: .button("Shuffle library"))
        XCTAssertNotNil(screen.find(.button(starting: "Now playing, Track 1-01")))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "playLibraryShuffled" },
            [RecordedCall("playLibraryShuffled")]
        )
    }

    @MainActor
    func testYourMenuShowsTheLibraryAdminsActions() async throws {
        let album = FakeAlbumPage.twelveDiscs
        let member = BridgeMemberRef(
            member: "member-1",
            name: "Lena Torvell",
            initials: "LT",
            avatarVersion: nil
        )
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [album.appearance],
                albumPages: [album],
                members: .fakeAlone(member)
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        try await screen.checkWork(.openPersonMenu, activating: .button("Your menu"))
        let actions = ["Add device", "Invite someone", "Playlists", "History", "Settings"]
        XCTAssertEqual(screen.elements.map(\.label).filter(actions.contains), actions)
        try await screen.closeMenu()
    }

    @MainActor
    func testAnArtistHeadingOpensTheArtistsPage() async throws {
        let (library, screen) = try await browseScreen()
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Group by artist"))
        try await screen.untilSettled()
        try await screen.checkWork(.openArtistFromGroup, activating: .button("Wilder Fenn"))
        XCTAssertNotNil(screen.find(.text("Wilder Fenn")))
        XCTAssertNotNil(screen.find(.text("Recorded the twelve-disc album.")))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "personHead.setId" },
            [RecordedCall("personHead.setId", Self.artist.personId)]
        )
    }
}

extension LibraryScreenTests {
    @MainActor
    /// The library screen on `view`, which the library opens on, so that
    /// the case opens no menu to reach it, once it shows `row`.
    private func browseScreen(
        on view: LibraryView = .albums,
        showing row: HostedQuery = .button(containing: "Twelve Discs, Wilder Fenn")
    ) async throws -> (FakeLibrary, HostedScreen) {
        let album = FakeAlbumPage.twelveDiscs
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [album.appearance],
                albumPages: [album],
                browseRows: Self.browseRows,
                albumSections: [
                    BridgeLibraryBrowseSection(
                        id: "wilder-fenn",
                        title: "Wilder Fenn",
                        image: nil,
                        firstPosition: 0,
                        albumCount: 1,
                        artistLines: [false]
                    )
                ],
                people: FakePeopleState(persons: [
                    FakePerson(
                        head: BridgePersonHead(
                            personId: Self.artist.personId,
                            name: Self.artist.name,
                            picture: nil,
                            alsoKnownAs: [],
                            linked: [],
                            unlinked: []
                        ),
                        shownText: BridgePersonShownText(
                            bio: BridgePersonBio(
                                text: "Recorded the twelve-disc album.",
                                source: .wikipedia
                            ),
                            links: []
                        )
                    )
                ])
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            on: view,
            showing: row,
            for: self
        )
        return (library, screen)
    }

    private static func browseRows(_ list: BridgeAlbumsList) -> BridgeAlbumsListRows {
        let album = FakeAlbumPage.twelveDiscs.appearance
        switch list {
        case .albumGrid(_, true):
            return .albums(rows: [
                BridgeAlbumAppearance(
                    album: album.album,
                    primaryReleaseUnplayable: false,
                    displayArtistLine: nil
                )
            ])
        case .albumGrid(let sort, false):
            let second = BridgeAlbumAppearance(
                album: BridgeAlbum(
                    id: "window-survey",
                    title: "Window Survey",
                    year: 2010,
                    isCompilation: false,
                    artistLine: .named("Yarrow Pell"),
                    primaryReleaseId: "window-survey-release",
                    cover: nil
                ),
                primaryReleaseUnplayable: false,
                displayArtistLine: .named("Yarrow Pell")
            )
            let criterion = sort[0]
            switch (criterion.field, criterion.direction) {
            case (.dateAdded, .descending), (.title, .ascending), (.artist, .ascending),
                (.year, .ascending):
                return .albums(rows: [album, second])
            default:
                return .albums(rows: [second, album])
            }
        case .artists(let sort):
            let second = BridgeArtistSummary(
                personId: "yarrow-pell",
                name: "Yarrow Pell",
                countLine: BridgeCountLabel(key: "core.library.album_count", count: 1),
                image: nil
            )
            return .artists(
                rows: sort == [.init(field: .name, direction: .ascending)]
                    ? [artist, second] : [second, artist]
            )
        case .composers(let sort):
            let second = BridgeComposerSummary(
                personId: "orla-teven",
                name: "Orla Teven",
                countLine: BridgeCountLabel(key: "core.library.work_count", count: 1),
                image: nil
            )
            return .composers(
                rows: sort == [.init(field: .name, direction: .ascending)]
                    ? [composer, second] : [second, composer]
            )
        }
    }

    @MainActor
    private func checkAlbumSort(
        _ interaction: Interaction,
        choosing item: String,
        field: BridgeSortField,
        direction: BridgeSortDirection = .descending,
        from initial: String? = nil
    ) async throws {
        let (library, screen) = try await browseScreen()
        try await openMore(on: screen, choosingFirst: initial)
        try await screen.checkWork(interaction, activating: .button(item))
        if field == .dateAdded && direction == .descending {
            assertOrder("Twelve Discs", before: "Window Survey", on: screen)
        }
        else {
            assertOrder("Window Survey", before: "Twelve Discs", on: screen)
        }
        assertList(
            .albumGrid(sort: [.init(field: field, direction: direction)], groupByArtist: false),
            in: library
        )
    }

    @MainActor
    private func checkPersonSort(
        _ interaction: Interaction,
        view: LibraryView,
        choosing item: String,
        from initial: String? = nil,
        list: BridgeAlbumsList,
        order: (first: String, second: String)
    ) async throws {
        let (library, screen) = try await browseScreen(
            on: view,
            showing: .button(starting: order.first)
        )
        try await openMore(on: screen, choosingFirst: initial)
        try await screen.checkWork(interaction, activating: .button(item))
        assertOrder(order.first, before: order.second, on: screen)
        assertList(list, in: library)
    }

    @MainActor
    private func openMore(on screen: HostedScreen, choosingFirst item: String?) async throws {
        try await screen.tap(.button("More"))
        if let item {
            try await screen.tap(.button(item))
            try await screen.untilSettled()
            try await screen.tap(.button("More"))
        }
        try await screen.untilSettled()
    }

    @MainActor
    private func assertList(
        _ list: BridgeAlbumsList,
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let call = library.line.calls.all.last { $0.name == "subscribeListView" }
        // The first window starts at the top and fits the height of the view it replaces.
        XCTAssertTrue(
            call?.arguments.hasPrefix("\(list), 0, ") == true,
            "Expected the list to open at the top: \(String(describing: call))",
            file: file,
            line: line
        )
    }

    @MainActor
    private func assertOrder(
        _ first: String,
        before second: String,
        on screen: HostedScreen,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let labels = screen.elements.map(\.label)
        XCTAssertEqual(
            labels.filter { $0.hasPrefix(first) || $0.hasPrefix(second) }
                .map {
                    $0.hasPrefix(first) ? first : second
                },
            [first, second],
            file: file,
            line: line
        )
    }

    @MainActor
    private func openAlbum() async throws -> HostedScreen {
        let screen = try await HostedScreen.fakeLibrary(
            FakeLibrary(),
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        try await screen.tap(Self.twelveDiscsTile)
        try await screen.untilSettled()
        XCTAssertNotNil(screen.find(Self.firstTrack))
        XCTAssertNotNil(screen.find(.button("Play")))
        return screen
    }

}

extension LibraryScreenTests {
    @MainActor
    @objc
    func testChoosingTitleShowsAlbumsSortedByTitle() async throws {
        try await checkAlbumSort(.sortAlbumsByTitle, choosing: "Title", field: .title)
    }

    @MainActor
    @objc
    func testChoosingArtistShowsAlbumsSortedByArtist() async throws {
        try await checkAlbumSort(.sortAlbumsByArtist, choosing: "Artist", field: .artist)
    }

    @MainActor
    @objc
    func testChoosingYearShowsAlbumsSortedByYear() async throws {
        try await checkAlbumSort(.sortAlbumsByYear, choosing: "Year", field: .year)
    }

    @MainActor
    @objc
    func testChoosingDateAddedShowsAlbumsSortedByDateAdded() async throws {
        try await checkAlbumSort(
            .sortAlbumsByDateAdded,
            choosing: "Date added",
            field: .dateAdded,
            from: "Title"
        )
    }

    @MainActor
    @objc
    func testReversingAlbumSortShowsTheOtherAlbumFirst() async throws {
        try await checkAlbumSort(
            .reverseAlbumSort,
            choosing: "Descending",
            field: .dateAdded,
            direction: .ascending
        )
    }

    @MainActor
    @objc
    func testChoosingNameShowsArtistsSortedByName() async throws {
        try await checkPersonSort(
            .sortArtistsByName,
            view: .artists,
            choosing: "Name",
            from: "Albums",
            list: .artists(sort: [.init(field: .name, direction: .ascending)]),
            order: (first: "Wilder Fenn", second: "Yarrow Pell")
        )
    }

    @MainActor
    @objc
    func testChoosingAlbumsShowsArtistsSortedByAlbumCount() async throws {
        try await checkPersonSort(
            .sortArtistsByAlbumCount,
            view: .artists,
            choosing: "Albums",
            list: .artists(sort: [.init(field: .albumCount, direction: .ascending)]),
            order: (first: "Yarrow Pell", second: "Wilder Fenn")
        )
    }

    @MainActor
    @objc
    func testReversingArtistSortShowsTheOtherArtistFirst() async throws {
        try await checkPersonSort(
            .reverseArtistSort,
            view: .artists,
            choosing: "Descending",
            list: .artists(sort: [.init(field: .name, direction: .descending)]),
            order: (first: "Yarrow Pell", second: "Wilder Fenn")
        )
    }

    @MainActor
    @objc
    func testChoosingNameShowsComposersSortedByName() async throws {
        try await checkPersonSort(
            .sortComposersByName,
            view: .composers,
            choosing: "Name",
            from: "Works",
            list: .composers(sort: [.init(field: .name, direction: .ascending)]),
            order: (first: "Bevan Sellick", second: "Orla Teven")
        )
    }

    @MainActor
    @objc
    func testChoosingWorksShowsComposersSortedByWorkCount() async throws {
        try await checkPersonSort(
            .sortComposersByWorkCount,
            view: .composers,
            choosing: "Works",
            list: .composers(sort: [.init(field: .workCount, direction: .ascending)]),
            order: (first: "Orla Teven", second: "Bevan Sellick")
        )
    }

    @MainActor
    @objc
    func testChoosingReleasesShowsComposersSortedByReleaseCount() async throws {
        try await checkPersonSort(
            .sortComposersByReleaseCount,
            view: .composers,
            choosing: "Releases",
            list: .composers(sort: [.init(field: .linkedReleaseCount, direction: .ascending)]),
            order: (first: "Orla Teven", second: "Bevan Sellick")
        )
    }

    @MainActor
    @objc
    func testReversingComposerSortShowsTheOtherComposerFirst() async throws {
        try await checkPersonSort(
            .reverseComposerSort,
            view: .composers,
            choosing: "Descending",
            list: .composers(sort: [.init(field: .name, direction: .descending)]),
            order: (first: "Orla Teven", second: "Bevan Sellick")
        )
    }
}
