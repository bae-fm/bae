import BaeKit
import FakeCore
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// Spec, §2.5, *Discogs' data notice*, on a person's page, their pictures,
/// their editor and its Link sheet.
extension PersonPageTests {
    @objc
    func testTheDiscogsNoticeInTheHeadOpensItsPage() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var person = Fixture.artistPage
        person.shownText = BridgePersonShownText(
            bio: BridgePersonBio(text: "A bio.", source: .discogs),
            links: nil,
            discogsPage: page
        )
        var opened: [URL] = []
        let (_, screen) = try await artistPage(page: person, openURL: { opened.append($0) })
        XCTAssertNil(screen.find(.text("From Discogs")))
        try await screen.checkWork(.personDiscogs(.openHeadNotice)) {
            try await screen.tap(.any(starting: "Data provided by Discogs."))
        }
        XCTAssertEqual(opened, [page])
    }

    @objc
    func testAPageWithNothingFromDiscogsHasNoNotice() async throws {
        let (_, screen) = try await artistPage()
        XCTAssertNotNil(screen.find(.text("From Wikipedia")))
        XCTAssertNil(screen.find(.any(starting: "Data provided by Discogs.")))
    }

    @objc
    func testTheDiscogsNoticeUnderTheMembersOpensItsPage() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var opened: [URL] = []
        let (library, screen) = try await artistPage(openURL: { opened.append($0) })
        let notice = HostedQuery.any(starting: "Data provided by Discogs.")
        XCTAssertNil(screen.find(notice))
        library.handle.fakePeople.publishPersonMembers(
            Fixture.members,
            of: .members,
            personId: Fixture.artistId,
            discogsPage: page
        )
        try await screen.untilSettled("the members' notice") { screen.find(notice) != nil }
        try await screen.checkWork(.personDiscogs(.openMembersNotice)) {
            try await screen.tap(notice)
        }
        XCTAssertEqual(opened, [page])
    }

    @objc
    func testTheDiscogsNoticesInTheEditorOpenTheRecordPage() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var opened: [URL] = []
        let screen = try await HostedScreen.fakeSheet(
            IosLibraryPersonEdit(head: Fixture.artistPage.head),
            in: fakeLibrary(personEditor: Fixture.editor(discogsPage: page)),
            openURL: { opened.append($0) },
            for: self
        )
        let notice = HostedQuery.any(starting: "Data provided by Discogs.")
        try await screen.untilSettled("the editor's notice") { screen.find(notice) != nil }

        try await screen.checkWork(.personDiscogs(.openEditorNotice)) {
            try await screen.tap(notice)
        }
        XCTAssertEqual(opened, [page])

        // The bio's menu shows a Discogs value, so it ends with the notice too.
        let bio = try XCTUnwrap(screen.all(.button("Source")).dropFirst().first)
        try await screen.activate(bio)
        try await screen.untilSettled("the bio's menu") { screen.all(notice).count == 2 }
        try await screen.checkWork(.personDiscogs(.openSourceMenuNotice)) {
            try await screen.activate(try XCTUnwrap(screen.all(notice).first))
        }
        XCTAssertEqual(opened, [page, page])
    }

    @objc
    func testAnEditorWithNothingFromDiscogsHasNoNotice() async throws {
        let (_, screen) = try await editor()
        XCTAssertNotNil(screen.find(.any(starting: Fixture.bio.text)))
        XCTAssertNil(screen.find(.any(starting: "Data provided by Discogs.")))
    }

    @objc
    func testTheDiscogsNoticeUnderACatalogsMatchesOpensItsSearch() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/discogs/search"))
        var opened: [URL] = []
        let clock = ManualClock()
        let screen = try await HostedScreen.fakeSheet(
            PersonLinkSheet(
                personId: Fixture.artistId,
                personName: Fixture.artist,
                catalog: .musicBrainz
            ),
            in: fakeLibrary(personEditor: Fixture.editor(searchPage: page)),
            openURL: { opened.append($0) },
            debounceClock: clock,
            for: self
        )
        let notice = HostedQuery.any(starting: "Data provided by Discogs.")
        try await screen.untilSettled()
        XCTAssertNil(screen.find(notice))

        try await typeCatalogQuery(on: screen, clock: clock)
        try await screen.untilSettled("the matches' notice") { screen.find(notice) != nil }
        try await screen.checkWork(.personDiscogs(.openLinkSheetNotice)) {
            try await screen.tap(notice)
        }
        XCTAssertEqual(opened, [page])
    }

    @objc
    func testTheDiscogsNoticesOnPicturesOpenTheirPage() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var kept = Fixture.pictures
        kept.pictures[1].discogsPage = page
        var opened: [URL] = []
        let library = fakeLibrary(
            pictures: kept,
            sourcePictures: Fixture.discogsSources(page: page)
        )
        let screen = try await HostedScreen.fakeSheet(
            IosLibraryPersonPictures(personId: Fixture.artistId),
            in: library,
            openURL: { opened.append($0) },
            for: self
        )
        try await screen.untilSettled()
        let notice = HostedQuery.any(starting: "Data provided by Discogs.")

        try await screen.checkWork(.personDiscogs(.openPicturesNotice)) {
            try await screen.tap(notice)
        }
        XCTAssertEqual(opened, [page])

        try await screen.tap(.button("From Discogs, not kept"))
        try await screen.untilSettled()
        XCTAssertNil(screen.find(.text("From Discogs, not kept")))
        try await screen.tap(notice)
        XCTAssertEqual(opened, [page, page])
        try await screen.tap(.button("Close"))
        try await screen.untilSettled()

        try await openSecondKeptPicture(on: screen)
        XCTAssertNotNil(screen.find(.text("Kept in your library")))
        try await screen.tap(notice)
        XCTAssertEqual(opened, [page, page, page])
    }
}
