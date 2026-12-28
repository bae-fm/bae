import BaeKit
import FakeCore
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// Spec, §2.3, *A lacked album's page* and *A lacked work's page*: a tap on
/// an album or work that a person's page lists and the library lacks opens a
/// page with what the catalogs say about it.
extension PersonPageTests {
    @objc
    func testALackedAlbumsRowOpensItsPageWithItsTracks() async throws {
        let (library, screen) = try await artistPage(page: Self.personWithLackedTitles)
        let albums = try XCTUnwrap(library.handle.albums() as? FakeAlbums)
        albums.lackedAlbums.change { $0 = ["salt-lantern": Self.saltLantern(held: nil)] }

        try await screen.checkWork(
            .lackedPage(.openAlbum),
            activating: .button(starting: "Salt Lantern")
        )

        assertCall("lackedAlbum.setId", "salt-lantern", in: library)
        XCTAssertNotNil(screen.find(.text("Not in your library")))
        XCTAssertNotNil(screen.find(.any(containing: "Tide Table")))
        // A track of an album the library lacks plays nothing.
        XCTAssertNil(screen.find(.button(containing: "Lamp Oil")))
        try await screen.checkWork(.lackedPage(.goBackFromAlbum), activating: .button("Back"))
        XCTAssertNotNil(screen.find(.button(starting: "Salt Lantern")))
    }

    @objc
    func testALackedAlbumTheLibraryHasGainedLinksToIt() async throws {
        let (library, screen) = try await artistPage(page: Self.personWithLackedTitles)
        let albums = try XCTUnwrap(library.handle.albums() as? FakeAlbums)
        let held = Fixture.pageAlbum.album.id
        albums.lackedAlbums.change { $0 = ["salt-lantern": Self.saltLantern(held: held)] }

        try await screen.tap(.button(starting: "Salt Lantern"))
        try await screen.untilSettled("the album's page") {
            screen.find(.button("View in library")) != nil
        }
        XCTAssertNil(screen.find(.text("Not in your library")))

        try await screen.checkWork(
            .lackedPage(.openHeldAlbum),
            activating: .button("View in library")
        )
        assertCall("albumHead.setId", held, in: library)
    }

    @objc
    func testALackedWorksRowOpensItsPageWithItsParts() async throws {
        let (library, screen) = try await artistPage(page: Self.personWithLackedTitles)
        library.handle.fakePeople.lackedWorks.change {
            $0 = ["unwritten-reach": Self.unwrittenReach]
        }

        try await screen.checkWork(
            .lackedPage(.openWork),
            activating: .button(starting: "Unwritten Reach")
        )

        assertCall("lackedWork.setId", "unwritten-reach", in: library)
        XCTAssertNotNil(screen.find(.button(starting: "I. Ford")))
        XCTAssertNotNil(screen.find(.any(containing: "Suite · Not in your library")))
        XCTAssertNotNil(screen.find(.button(starting: Fixture.member)))
        try await screen.checkWork(.lackedPage(.goBackFromWork), activating: .button("Back"))
        XCTAssertNotNil(screen.find(.button(starting: "Unwritten Reach")))
    }

    /// The artist whose lists name one album and one work the library lacks.
    static let personWithLackedTitles = FakePerson(
        head: Fixture.artistHead,
        sections: [
            BridgeListedSection.ofLibrary(
                kind: .albums,
                count: 1,
                shown: 1,
                most: 5,
                showsSeeAll: false
            ),
            BridgeListedSection.ofLibrary(
                kind: .works,
                count: 1,
                shown: 1,
                most: 5,
                showsSeeAll: false
            ),
        ],
        shownText: Fixture.emptyText,
        listing: BridgePersonListing(
            sections: [
                lackedSection(.albums),
                lackedSection(.works),
            ],
            notice: nil
        ),
        listedAlbums: [
            .albums: [
                .lacked(
                    item: BridgeLackedItem(
                        id: "salt-lantern",
                        title: "Salt Lantern",
                        year: 1975,
                        credit: nil,
                        coverUrl: nil
                    )
                )
            ]
        ],
        listedWorks: [
            .lacked(
                item: BridgeLackedItem(
                    id: "unwritten-reach",
                    title: "Unwritten Reach",
                    year: nil,
                    credit: Fixture.composer,
                    coverUrl: nil
                )
            )
        ]
    )

    private static func lackedSection(_ kind: BridgePersonSectionKind) -> BridgeListedSection {
        BridgeListedSection(
            kind: kind,
            count: 1,
            held: 0,
            shown: 1,
            most: 5,
            showsSeeAll: false,
            discogsPage: nil
        )
    }

    static func saltLantern(
        held: String?,
        sections: [BridgeCreditsSection] = []
    ) -> BridgeLackedAlbum {
        BridgeLackedAlbum(
            title: "Salt Lantern",
            year: 1975,
            coverUrl: nil,
            catalogs: [],
            heldAlbumId: held,
            content: .kept(
                album: BridgeKeptLackedAlbum(
                    artistLine: .named(Fixture.artist),
                    discogsPage: nil,
                    trackGroups: [
                        BridgeLackedTrackGroup(
                            heading: nil,
                            tracks: [track("1", "Tide Table"), track("2", "Lamp Oil")],
                            secondColumnStart: nil
                        )
                    ],
                    sections: sections
                )
            )
        )
    }

    private static func track(_ position: String, _ title: String) -> BridgeLackedTrack {
        BridgeLackedTrack(position: position, title: title, artistLine: nil, duration: nil)
    }

    static let unwrittenReach = lackedWork(
        title: "Unwritten Reach",
        part: .lacked(workKey: "unwritten-reach-ford")
    )

    /// A suite by the member, with one part, "I. Ford", whose page is `part`,
    /// which the library holds as `held` once it does.
    static func lackedWork(
        title: String,
        part: BridgeWorkPage,
        held: String? = nil
    ) -> BridgeLackedWork {
        BridgeLackedWork(
            title: title,
            musicbrainzUrl: URL(string: "https://example.com/musicbrainz")!,
            heldWorkId: held,
            content: .kept(
                work: BridgeKeptLackedWork(
                    workType: "Suite",
                    writers: [
                        BridgeLackedWorkWriter(
                            name: Fixture.member,
                            link: .artist(id: Fixture.memberId),
                            picture: nil,
                            role: .word("Composer")
                        )
                    ],
                    parts: [
                        BridgeLackedWorkPart(
                            page: part,
                            title: "I. Ford",
                            writers: Fixture.composer
                        )
                    ]
                )
            )
        )
    }
}
