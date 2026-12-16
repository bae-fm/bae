import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The library's grid, lists and menus.
final class LibraryScreenTests: XCTestCase {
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
        let over = try await screen.counting("going back from an album") {
            try back.activate(menus: screen.menus)
            try await screen.untilSettled()
            return WorkBudgets.overBudget(.closeAlbumByBackButton, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(screen.find(Self.twelveDiscsTile))
        XCTAssertNil(screen.find(Self.firstTrack))
    }

    /// A swipe from the leading edge that ends most of the way across goes
    /// back to the grid.
    @MainActor
    func testASwipeFromTheEdgeClosesAnAlbum() async throws {
        let screen = try await openAlbum()
        let over = try await screen.counting("swiping back from an album") {
            try await screen.swipeBack(screen.window.bounds.width * 0.9)
            try await screen.untilSettled()
            return WorkBudgets.overBudget(.closeAlbumBySwipe, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(screen.find(Self.twelveDiscsTile))
        XCTAssertNil(screen.find(Self.firstTrack))
    }

    @MainActor
    func testChoosingArtistsShowsArtistRows() async throws {
        let (library, screen) = try await browseScreen()
        try await screen.tap(.button("Albums"))
        try await choose("Artists", counting: .showArtists, on: screen)
        XCTAssertNotNil(screen.find(.button(containing: "Wilder Fenn, 2 albums")))
        XCTAssertNil(screen.find(Self.twelveDiscsTile))
        assertList(.artists(sort: [.init(field: .name, direction: .ascending)]), in: library)
    }

    @MainActor
    func testChoosingComposersShowsComposerRows() async throws {
        let (library, screen) = try await browseScreen()
        try await screen.tap(.button("Albums"))
        try await choose("Composers", counting: .showComposers, on: screen)
        XCTAssertNotNil(screen.find(.button(containing: "Bevan Sellick, 2 works")))
        XCTAssertNil(screen.find(Self.twelveDiscsTile))
        assertList(.composers(sort: [.init(field: .name, direction: .ascending)]), in: library)
    }

    @MainActor
    func testChoosingAlbumsReturnsToTheGrid() async throws {
        let (library, screen) = try await browseScreen(showing: "Artists")
        try await screen.tap(.button("Artists"))
        try await choose("Albums", counting: .showAlbums, on: screen)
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
        try await choose("Group by artist", counting: .groupAlbumsByArtist, on: screen)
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
        try await choose("Group by artist", counting: .ungroupAlbums, on: screen)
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
    func testChoosingTitleShowsAlbumsSortedByTitle() async throws {
        try await checkAlbumSort(.sortAlbumsByTitle, choosing: "Title", field: .title)
    }

    @MainActor
    func testChoosingArtistShowsAlbumsSortedByArtist() async throws {
        try await checkAlbumSort(.sortAlbumsByArtist, choosing: "Artist", field: .artist)
    }

    @MainActor
    func testChoosingYearShowsAlbumsSortedByYear() async throws {
        try await checkAlbumSort(.sortAlbumsByYear, choosing: "Year", field: .year)
    }

    @MainActor
    func testChoosingDateAddedShowsAlbumsSortedByDateAdded() async throws {
        try await checkAlbumSort(
            .sortAlbumsByDateAdded,
            choosing: "Date added",
            field: .dateAdded,
            from: "Title"
        )
    }

    @MainActor
    func testReversingAlbumSortShowsTheOtherAlbumFirst() async throws {
        try await checkAlbumSort(
            .reverseAlbumSort,
            choosing: "Descending",
            field: .dateAdded,
            direction: .ascending
        )
    }

    @MainActor
    func testChoosingNameShowsArtistsSortedByName() async throws {
        try await checkPersonSort(
            .sortArtistsByName,
            view: "Artists",
            choosing: "Name",
            from: "Albums",
            list: .artists(sort: [.init(field: .name, direction: .ascending)]),
            first: "Wilder Fenn",
            second: "Yarrow Pell"
        )
    }

    @MainActor
    func testChoosingAlbumsShowsArtistsSortedByAlbumCount() async throws {
        try await checkPersonSort(
            .sortArtistsByAlbumCount,
            view: "Artists",
            choosing: "Albums",
            list: .artists(sort: [.init(field: .albumCount, direction: .ascending)]),
            first: "Yarrow Pell",
            second: "Wilder Fenn"
        )
    }

    @MainActor
    func testReversingArtistSortShowsTheOtherArtistFirst() async throws {
        try await checkPersonSort(
            .reverseArtistSort,
            view: "Artists",
            choosing: "Descending",
            list: .artists(sort: [.init(field: .name, direction: .descending)]),
            first: "Yarrow Pell",
            second: "Wilder Fenn"
        )
    }

    @MainActor
    func testChoosingNameShowsComposersSortedByName() async throws {
        try await checkPersonSort(
            .sortComposersByName,
            view: "Composers",
            choosing: "Name",
            from: "Works",
            list: .composers(sort: [.init(field: .name, direction: .ascending)]),
            first: "Bevan Sellick",
            second: "Orla Teven"
        )
    }

    @MainActor
    func testChoosingWorksShowsComposersSortedByWorkCount() async throws {
        try await checkPersonSort(
            .sortComposersByWorkCount,
            view: "Composers",
            choosing: "Works",
            list: .composers(sort: [.init(field: .workCount, direction: .ascending)]),
            first: "Orla Teven",
            second: "Bevan Sellick"
        )
    }

    @MainActor
    func testChoosingReleasesShowsComposersSortedByReleaseCount() async throws {
        try await checkPersonSort(
            .sortComposersByReleaseCount,
            view: "Composers",
            choosing: "Releases",
            list: .composers(sort: [.init(field: .linkedReleaseCount, direction: .ascending)]),
            first: "Orla Teven",
            second: "Bevan Sellick"
        )
    }

    @MainActor
    func testReversingComposerSortShowsTheOtherComposerFirst() async throws {
        try await checkPersonSort(
            .reverseComposerSort,
            view: "Composers",
            choosing: "Descending",
            list: .composers(sort: [.init(field: .name, direction: .descending)]),
            first: "Orla Teven",
            second: "Bevan Sellick"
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
                playAnswer: BridgePlaybackValues(
                    state: .playing(
                        track: BridgeNowPlayingTrack(
                            track: BridgePlayingTrack(
                                trackId: track.trackId,
                                durationMs: track.durationMs
                            ),
                            display: .library(track: track)
                        )
                    ),
                    volume: 1,
                    isMuted: false,
                    remote: .local,
                    failure: nil
                )
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        try await screen.tap(.button("More"))
        try await choose("Shuffle library", counting: .shuffleLibrary, on: screen)
        XCTAssertNotNil(screen.find(.button(starting: "Now playing, Track 1-01")))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "playLibraryShuffled" },
            [RecordedCall("playLibraryShuffled")]
        )
    }

    @MainActor
    func testYourMenuShowsTheLibraryAdminsActions() async throws {
        let album = FakeAlbumPage.twelveDiscs
        let member = BridgeMemberRef(member: "member-1", name: "Lena Torvell", initials: "LT")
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
        try await choose("Your menu", counting: .openPersonMenu, on: screen)
        let actions = ["Add device", "Invite someone", "Playlists", "History", "Settings"]
        XCTAssertEqual(screen.elements.map(\.label).filter(actions.contains), actions)
        try await screen.closeMenu()
    }

    @MainActor
    private func browseScreen(showing view: String = "Albums") async throws -> (
        FakeLibrary, HostedScreen
    ) {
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
                        ),
                        sections: []
                    )
                ])
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        if view != "Albums" {
            try await screen.tap(.button("Albums"))
            try await screen.tap(.button(view))
            try await screen.untilSettled()
        }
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
        try await choose(item, counting: interaction, on: screen)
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
        view: String,
        choosing item: String,
        from initial: String? = nil,
        list: BridgeAlbumsList,
        first: String,
        second: String
    ) async throws {
        let (library, screen) = try await browseScreen(showing: view)
        try await openMore(on: screen, choosingFirst: initial)
        try await choose(item, counting: interaction, on: screen)
        assertOrder(first, before: second, on: screen)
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
    private func choose(
        _ item: String,
        counting interaction: Interaction,
        on screen: HostedScreen,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        _ = try await screen.element(.button(item))
        try await screen.untilSettled()
        let over = try await screen.counting(String(describing: interaction)) {
            try await screen.tap(.button(item))
            try await screen.untilSettled()
            return WorkBudgets.overBudget(interaction, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"), file: file, line: line)
    }

    @MainActor
    private func assertList(
        _ list: BridgeAlbumsList,
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        XCTAssertEqual(
            library.line.calls.all.last { $0.name == "subscribeListView" },
            RecordedCall("subscribeListView", "\(list)"),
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

    @MainActor
    func testTheViewMenuOpensAnArtistsPage() async throws {
        let screen = try await HostedScreen.library(for: self)
        try await screen.tap(.button("Albums"))
        try await screen.tap(.button("Artists"))
        try await screen.tap(.button(starting: "The Cold Assassins"))
        _ = try await screen.element(.button(starting: "Paper Lanterns"))
    }

    @MainActor
    func testAnArtistHeadingOpensTheArtistsPage() async throws {
        let (library, screen) = try await browseScreen()
        try await screen.tap(.button("More"))
        try await screen.tap(.button("Group by artist"))
        try await screen.untilSettled()
        try await choose("Wilder Fenn", counting: .openArtistFromGroup, on: screen)
        XCTAssertNotNil(screen.find(.text("Wilder Fenn")))
        XCTAssertNotNil(screen.find(.text("Recorded the twelve-disc album.")))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "personHead.setId" },
            [RecordedCall("personHead.setId", Self.artist.personId)]
        )
    }
}
