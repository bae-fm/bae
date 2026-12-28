import BaeKit
import FakeCore
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// The taps on the pages of an album and of a work that the library lacks:
/// their writers, parts, credited works and View in library.
extension PersonPageTests {
    @objc
    func testAWriterOnALackedWorksPageOpensTheirPage() async throws {
        let (library, screen) = try await lackedWorkScreen(Self.unwrittenReach)

        try await screen.checkWork(
            .lackedPage(.openWriter),
            activating: .button(starting: Fixture.member)
        )

        assertCall("personHead.setId", Fixture.memberId, in: library)
        XCTAssertNotNil(screen.find(.text(Fixture.member)))
    }

    @objc
    func testAPartThatTheLibraryLacksOpensItsOwnPage() async throws {
        let (library, screen) = try await lackedWorkScreen(Self.unwrittenReach)

        try await screen.checkWork(
            .lackedPage(.openLackedPart),
            activating: .button(starting: "I. Ford")
        )

        assertCall("lackedWork.setId", "unwritten-reach-ford", in: library)
    }

    @objc
    func testAPartThatTheLibraryHoldsOpensTheWork() async throws {
        let (library, screen) = try await lackedWorkScreen(
            Self.lackedWork(title: "Unwritten Reach", part: .held(workId: Fixture.work.workId))
        )

        try await screen.checkWork(
            .lackedPage(.openHeldPart),
            activating: .button(starting: "I. Ford")
        )

        assertCall("workHead.setId", Fixture.work.workId, in: library)
    }

    @objc
    func testALackedWorkTheLibraryHasGainedLinksToIt() async throws {
        let (library, screen) = try await lackedWorkScreen(
            Self.lackedWork(
                title: "Unwritten Reach",
                part: .lacked(workKey: "unwritten-reach-ford"),
                held: Fixture.work.workId
            )
        )
        XCTAssertNil(screen.find(.any(containing: "Not in your library")))

        try await screen.checkWork(
            .lackedPage(.openHeldWork),
            activating: .button("View in library")
        )

        assertCall("workHead.setId", Fixture.work.workId, in: library)
    }

    @objc
    func testAWorkInALackedAlbumsCreditsThatTheLibraryHoldsOpensIt() async throws {
        let (library, screen) = try await lackedAlbumScreen(
            credited: Self.creditedWork("Harbor Study", page: .held(workId: Fixture.work.workId))
        )

        try await screen.checkWork(.lackedPage(.openHeldWorkFromAlbum)) {
            try await screen.tap(.any(starting: "Harbor Study"))
        }

        assertCall("workHead.setId", Fixture.work.workId, in: library)
    }

    @objc
    func testAWorkInALackedAlbumsCreditsThatTheLibraryLacksOpensItsPage() async throws {
        let (library, screen) = try await lackedAlbumScreen(
            credited: Self.creditedWork("Harbor Study", page: .lacked(workKey: "harbor-study"))
        )

        try await screen.checkWork(.lackedPage(.openLackedWorkFromAlbum)) {
            try await screen.tap(.any(starting: "Harbor Study"))
        }

        assertCall("lackedWork.setId", "harbor-study", in: library)
    }

    /// The page of the lacked work `work`, opened from its row.
    private func lackedWorkScreen(
        _ work: BridgeLackedWork
    ) async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await artistPage(page: Self.personWithLackedTitles)
        library.handle.fakePeople.lackedWorks.change { $0 = ["unwritten-reach": work] }
        try await screen.tap(.button(starting: "Unwritten Reach"))
        try await screen.untilSettled("the work's page") {
            screen.find(.button(starting: "I. Ford")) != nil
        }
        return (library, screen)
    }

    /// The page of the lacked album whose credits name `credited`, opened from
    /// its row.
    private func lackedAlbumScreen(
        credited: BridgeDetailsWork
    ) async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await artistPage(page: Self.personWithLackedTitles)
        let albums = try XCTUnwrap(library.handle.albums() as? FakeAlbums)
        albums.lackedAlbums.change {
            $0 = [
                "salt-lantern": Self.saltLantern(
                    held: nil,
                    sections: [.works(heading: .works, works: [credited])]
                )
            ]
        }
        try await screen.tap(.button(starting: "Salt Lantern"))
        try await screen.untilSettled("the album's page") {
            screen.find(.any(starting: credited.title)) != nil
        }
        return (library, screen)
    }

    private static func creditedWork(
        _ title: String,
        page: BridgeWorkPage
    ) -> BridgeDetailsWork {
        BridgeDetailsWork(
            workId: title,
            title: title,
            depth: 0,
            page: page,
            composers: nil,
            tracks: nil
        )
    }
}
