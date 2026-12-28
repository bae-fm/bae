import BaeKit
import FakeCore
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// Spec, §2.3, *A person's page* and *The catalogs' lists*: the albums and
/// works the library holds come first and the ones it lacks follow them, See
/// all lists the same items in the same order, the headings count both, and
/// one line above the sections says where the lists are not saved whole.
extension PersonPageTests {
    @objc
    func testTheAlbumsTheLibraryLacksFollowItsOwn() async throws {
        let (_, screen) = try await artistPage(page: Self.listedAlbumsArtist())

        XCTAssertNotNil(screen.find(.any(containing: "4, 3 in your library")))
        XCTAssertEqual(order(of: Self.albumTitles, on: screen), Self.albumTitles)
        XCTAssertNotNil(screen.find(.any(starting: Self.lackedAlbumWords)))
        XCTAssertNil(screen.find(.button(starting: Self.lackedAlbum.title)))
        let held = try XCTUnwrap(screen.find(.button(starting: Self.albumTitles[0])))
        XCTAssertFalse(held.label.contains("Not in your library"))
    }

    @objc
    func testTheWorksTheLibraryLacksFollowItsOwn() async throws {
        let (library, screen) = try await artistPage(page: Self.listedWorksArtist)

        XCTAssertNotNil(screen.find(.any(containing: "3, 2 in your library")))
        XCTAssertEqual(order(of: Self.workTitles, on: screen), Self.workTitles)
        XCTAssertNotNil(
            screen.find(.any(starting: "Unwritten Reach, Idrava Pellint, Not in your library"))
        )
        XCTAssertNil(screen.find(.button(starting: "Unwritten Reach")))
        let catalogued = try XCTUnwrap(screen.find(.button(starting: "Tide Survey")))
        XCTAssertFalse(catalogued.label.contains("Not in your library"))

        try await screen.tap(.button(starting: "Tide Survey"))
        try await screen.untilSettled()
        assertCall("workHead.setId", "tide-survey", in: library)
    }

    @objc
    func testSeeAllListsTheSameAlbumsInTheSameOrder() async throws {
        let discogs = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var person = Self.listedAlbumsArtist(shown: 2, notice: .unreachable)
        person.wholeListDiscogsPage = discogs
        var opened: [URL] = []
        let (_, screen) = try await artistPage(page: person, openURL: { opened.append($0) })
        let notice = HostedQuery.any(starting: "Data provided by Discogs.")
        XCTAssertNil(screen.find(.any(starting: Self.lackedAlbum.title)))
        XCTAssertNil(screen.find(notice))

        try await screen.tap(.button(starting: "See all"))
        try await screen.untilSettled("the whole list") { screen.find(notice) != nil }

        XCTAssertEqual(order(of: Self.albumTitles, on: screen), Self.albumTitles)
        XCTAssertNotNil(screen.find(.any(starting: Self.lackedAlbumWords)))
        XCTAssertNil(screen.find(.any(starting: "bae cannot reach")))
        try await screen.tap(notice)
        XCTAssertEqual(opened, [discogs])
    }

    @objc
    func testTheDiscogsNoticeUnderTheAlbumsOpensItsPage() async throws {
        let discogs = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var opened: [URL] = []
        let (_, screen) = try await artistPage(
            page: Self.listedAlbumsArtist(discogsPage: discogs),
            openURL: { opened.append($0) }
        )

        try await screen.checkWork(.personDiscogs(.openAlbumsNotice)) {
            try await screen.tap(.any(starting: "Data provided by Discogs."))
        }

        XCTAssertEqual(opened, [discogs])
    }

    @objc
    func testALineSaysMoreAlbumsAndWorksAreBeingFetched() async throws {
        try await checkTheLine(.fetching, "Fetching more albums and works")
    }

    @objc
    func testALineSaysACatalogCannotBeReached() async throws {
        try await checkTheLine(.unreachable, "bae cannot reach MusicBrainz or Discogs")
    }

    @objc
    func testALineSaysNoCatalogHasARecordOfThePerson() async throws {
        try await checkTheLine(.noRecord, "bae has no MusicBrainz or Discogs record")
    }

    /// The page shows the line `words` while the listing says `notice`, and
    /// none before or after.
    private func checkTheLine(_ notice: BridgeListsNotice, _ words: String) async throws {
        let (library, screen) = try await artistPage(page: Self.listedAlbumsArtist())
        let line = HostedQuery.any(starting: words)
        XCTAssertNil(screen.find(line))

        library.handle.fakePeople.publishListing(
            Self.albumsListing(notice: notice),
            for: Fixture.artistId
        )
        try await screen.untilSettled("the line") { screen.find(line) != nil }

        library.handle.fakePeople.publishListing(
            Self.albumsListing(),
            for: Fixture.artistId
        )
        try await screen.untilSettled("no line") { screen.find(line) == nil }
    }

    @objc
    func testALackedAlbumsCoverIsFetchedAndAFailedFetchLeavesNoRetry() async throws {
        let address = "https://example.test/salt-lantern.jpg"
        var item = Self.lackedAlbum
        item.coverUrl = address
        var person = Self.listedAlbumsArtist()
        person.listedAlbums[.albums]?[3] = .lacked(item: item)
        let row = HostedQuery.button(starting: Fixture.artist)
        let (library, screen) = try await peopleList(.artists, showing: row, artist: person)
        library.handle.fakePeople.catalogCoverError.change {
            $0 = .Diagnostic(category: .network, detail: "the catalog did not answer")
        }

        try await screen.tap(row)
        try await screen.untilSettled("the cover's fetch") {
            library.line.calls.all.contains {
                $0 == RecordedCall("fetchCatalogCoverBytes", address)
            }
        }
        try await screen.untilSettled()

        XCTAssertNil(screen.find(.button(starting: item.title)))
        XCTAssertNil(screen.find(.any(containing: "Try loading the image again")))
        XCTAssertNotNil(screen.find(.any(starting: Self.lackedAlbumWords)))
    }

    /// The titles of the artist's albums, the library's three and then the one
    /// it lacks.
    private static let albumTitles = [
        Fixture.pageAlbum.album.title, FakeAlbumPage.twelveDiscs.appearance.album.title,
        Fixture.wholeListAlbum.album.title, lackedAlbum.title,
    ]
    private static let workTitles = [
        AlbumPageFixture.work.title, "Tide Survey", "Unwritten Reach",
    ]
    private static let lackedAlbum = BridgeLackedItem(
        id: "salt-lantern",
        title: "Salt Lantern",
        year: 1975,
        credit: nil,
        coverUrl: nil
    )
    private static let lackedAlbumWords = "Salt Lantern, 1975, Not in your library"

    private static func albumsSection(shown: UInt64 = 4, discogsPage: URL? = nil)
        -> BridgeListedSection
    {
        BridgeListedSection(
            kind: .albums,
            count: 4,
            held: 3,
            shown: shown,
            most: shown,
            showsSeeAll: shown < 4,
            discogsPage: discogsPage
        )
    }

    private static func albumsListing(
        shown: UInt64 = 4,
        discogsPage: URL? = nil,
        notice: BridgeListsNotice? = nil
    ) -> BridgePersonListing {
        BridgePersonListing(
            sections: [albumsSection(shown: shown, discogsPage: discogsPage)],
            notice: notice
        )
    }

    /// The artist whose *Albums* list has the library's three albums and one
    /// it lacks, of which the page shows the first `shown`.
    private static func listedAlbumsArtist(
        shown: UInt64 = 4,
        discogsPage: URL? = nil,
        notice: BridgeListsNotice? = nil
    ) -> FakePerson {
        FakePerson(
            head: Fixture.artistHead,
            sections: [
                BridgeListedSection.ofLibrary(
                    kind: .albums,
                    count: 4,
                    shown: shown,
                    most: shown,
                    showsSeeAll: shown < 4
                )
            ],
            shownText: Fixture.emptyText,
            listing: albumsListing(shown: shown, discogsPage: discogsPage, notice: notice),
            listedAlbums: [
                .albums: Fixture.listedAlbums.map { .held(album: $0) }
                    + [.lacked(item: lackedAlbum)]
            ]
        )
    }

    /// The artist whose *Works* list has a work of each kind.
    private static let listedWorksArtist = FakePerson(
        head: Fixture.artistHead,
        sections: [
            BridgeListedSection.ofLibrary(
                kind: .works,
                count: 3,
                shown: 3,
                most: 5,
                showsSeeAll: false
            )
        ],
        shownText: Fixture.emptyText,
        listing: BridgePersonListing(
            sections: [
                BridgeListedSection(
                    kind: .works,
                    count: 3,
                    held: 2,
                    shown: 3,
                    most: 5,
                    showsSeeAll: false,
                    discogsPage: nil
                )
            ],
            notice: nil
        ),
        listedWorks: [
            .credited(
                work: BridgePersonWork(
                    id: 1,
                    work: AlbumPageFixture.work,
                    part: false,
                    pageWorkId: AlbumPageFixture.work.workId
                )
            ),
            .catalogued(
                work: BridgeWorkSummary(
                    workId: "tide-survey",
                    title: "Tide Survey",
                    composerNames: Fixture.composer,
                    representativeCover: nil
                )
            ),
            .lacked(
                item: BridgeLackedItem(
                    id: "unwritten-reach",
                    title: "Unwritten Reach",
                    year: nil,
                    credit: Fixture.composer,
                    coverUrl: nil
                )
            ),
        ]
    )

    /// `titles` in the order their rows read down the screen.
    private func order(of titles: [String], on screen: HostedScreen) -> [String] {
        titles.compactMap { title in
            screen.find(.any(starting: title + ",")).map { (title: title, top: $0.frame.minY) }
        }
        .sorted { $0.top < $1.top }
        .map(\.title)
    }
}
