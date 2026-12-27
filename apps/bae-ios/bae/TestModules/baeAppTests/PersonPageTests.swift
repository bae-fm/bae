import BaeKit
import BaeKitServices
import FakeCore
import XCTest

@testable import IosLibrary
@testable import IosServices
@testable import baeAppTestSupport

@MainActor
final class PersonPageTests: HostedTestCase {
    private typealias Fixture = PersonPageFixture
    private static let artist = HostedQuery.button(starting: Fixture.artist)
    private static let composer = HostedQuery.button(starting: Fixture.composer)
    private static let options = HostedQuery.button("More")
    private static let mergeCandidate = HostedQuery.button(containing: Fixture.member + ", Members")

    func testAnArtistRowOpensTheArtistPage() async throws {
        let (library, screen) = try await peopleList(
            .artists,
            showing: Self.artist,
            artist: Fixture.artistWithAlbums
        )
        try await screen.checkWork(.openListedArtist, activating: Self.artist)
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertNotNil(screen.find(.button("Artists")))
        XCTAssertNotNil(screen.find(.button(starting: Fixture.pageAlbum.album.title)))
        assertCall("personHead.setId", Fixture.artistId, in: library)
    }

    func testAComposerRowOpensTheComposerPage() async throws {
        let (library, screen) = try await peopleList(
            .composers,
            showing: Self.composer,
            composer: Fixture.composerHeader
        )
        try await screen.checkWork(.openListedComposer, activating: Self.composer)
        XCTAssertNotNil(screen.find(.text(Fixture.composer)))
        XCTAssertNotNil(screen.find(.button("Composers")))
        assertCall("personHead.setId", Fixture.composerId, in: library)
    }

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
        try await screen.checkWork(.openDiscogsPageFromPersonHead) {
            try await screen.tap(.any(starting: "Data provided by Discogs."))
        }
        XCTAssertEqual(opened, [page])
    }

    func testAPageWithNothingFromDiscogsHasNoNotice() async throws {
        let (_, screen) = try await artistPage()
        XCTAssertNotNil(screen.find(.text("From Wikipedia")))
        XCTAssertNil(screen.find(.any(starting: "Data provided by Discogs.")))
    }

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
        try await screen.tap(notice)
        XCTAssertEqual(opened, [page])
    }

    func testSeeAllShowsTheAlbumsOmittedFromTheArtistPage() async throws {
        let (library, screen) = try await artistPage(page: Fixture.artistWithAlbums)
        let lastAlbum = HostedQuery.button(starting: Fixture.wholeListAlbum.album.title)
        XCTAssertNil(screen.find(lastAlbum))
        let before = library.line.calls.all.count
        try await screen.checkWork(
            .seeAllPersonAlbums,
            activating: .button(starting: "See all"),
            setupIsSettled: true
        )
        XCTAssertNotNil(screen.find(.any(containing: "Albums · " + Fixture.artist)))
        XCTAssertNotNil(screen.find(lastAlbum))

        let list = BridgePeopleList.personSection(personId: Fixture.artistId, section: .albums)
        let calls = library.line.calls.all.dropFirst(before)
        XCTAssertEqual(
            calls.filter { $0.name == "people.subscribeListCount" },
            [RecordedCall("people.subscribeListCount", "\(list)")]
        )
        let windows = calls.filter { $0.name == "people.subscribeListView" }
        XCTAssertEqual(windows.count, 1)
        XCTAssertTrue(windows.first?.arguments.hasPrefix("\(list), ") == true)
        XCTAssertEqual(
            calls.filter { $0.name == "subscribePersonHead" },
            [RecordedCall("subscribePersonHead")]
        )
        XCTAssertEqual(
            calls.filter { $0.name == "personHead.setId" },
            [RecordedCall("personHead.setId", Fixture.artistId)]
        )
    }

    func testBackFromTheWholeListReturnsToTheArtist() async throws {
        let (library, screen) = try await artistPage(page: Fixture.artistWithAlbums)
        try await screen.tap(.button(starting: "See all"))
        try await screen.untilSettled()
        let before = library.line.calls.all.count
        try await screen.checkWork(
            .closePersonSection,
            activating: .button("Back"),
            setupIsSettled: true
        )
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertNotNil(screen.find(.button(starting: "See all")))
        XCTAssertFalse(
            library.line.calls.all.dropFirst(before)
                .filter { $0.name == "PersonHeadSubscription.cancel" }
                .isEmpty,
            "Back did not cancel the section's person header subscription"
        )
    }

    func testAnAlbumRowOnTheArtistPageOpensTheAlbum() async throws {
        let (library, screen) = try await artistPage(page: Fixture.artistWithAlbums)
        try await screen.checkWork(
            .openAlbumFromPerson,
            activating: .button(starting: Fixture.pageAlbum.album.title)
        )
        XCTAssertNotNil(screen.find(.button("Album options")))
        XCTAssertNotNil(screen.find(.button(containing: AlbumPageFixture.trackTitle)))
        assertCall("albumHead.setId", Fixture.pageAlbum.album.id, in: library)
    }

    func testAMemberRowOpensTheMemberPage() async throws {
        let (library, screen) = try await artistPage()
        try await screen.checkWork(.openBandMember, activating: .button(starting: Fixture.member))
        XCTAssertNotNil(screen.find(.text(Fixture.member)))
        assertCall("personHead.setId", Fixture.memberId, in: library)
    }

    func testAWorkRowOpensTheWorkPage() async throws {
        let (library, screen) = try await composerPage()
        try await screen.checkWork(.openWorkFromPerson) {
            try await screen.tap(.button(starting: Fixture.work.title))
        }
        XCTAssertNotNil(screen.find(.button(starting: AlbumPageFixture.part.title)))
        assertCall("workHead.setId", Fixture.work.workId, in: library)
    }

    func testAWebsiteLinkAsksBeforeOpeningIt() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await screen.checkWork(.askToOpenPersonWebsite) {
            try await screen.tap(.any(starting: "Website"))
        }
        XCTAssertNotNil(screen.find(.any(starting: "Open link?")))
        XCTAssertNotNil(screen.find(.button("Open")))
        XCTAssertTrue(opened.isEmpty)
    }

    func testAMusicBrainzLinkOpensTheCatalogWithoutAQuestion() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await screen.checkWork(.openPersonTrustedLink) {
            try await screen.tap(.any(starting: "MusicBrainz"))
        }
        XCTAssertEqual(opened.map(\.absoluteString), [Fixture.catalogLink.url])
        XCTAssertNil(screen.find(.any(starting: "Open link?")))
    }

    func testConfirmingAWebsiteLinkOpensItsAddress() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await screen.tap(.any(starting: "Website"))
        try await screen.checkWork(.openPersonWebsite) {
            try await screen.tap(.button("Open"))
        }
        XCTAssertEqual(opened.map(\.absoluteString), [Fixture.website.url])
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
    }

    func testCancellingAWebsiteLinkKeepsTheArtistPageOpen() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await screen.tap(.any(starting: "Website"))
        try await screen.checkWork(.cancelPersonWebsite) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertTrue(opened.isEmpty)
        XCTAssertNil(screen.find(.any(starting: "Open link?")))
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
    }

    func testAPartRowOpensTheWorkItIsPartOf() async throws {
        let (library, screen) = try await composerPage()
        try await screen.checkWork(
            .openPartFromPerson,
            activating: .button(starting: Fixture.part.title)
        )
        XCTAssertNotNil(screen.find(.any(starting: Fixture.work.title)))
        XCTAssertNotNil(screen.find(.button(starting: AlbumPageFixture.part.title)))
        assertCall("workHead.setId", Fixture.work.workId, in: library)
    }

    func testEditShowsThePicturesFieldsAndLinkedRecords() async throws {
        let (library, screen) = try await artistPage()
        try await screen.tap(Self.options)
        let before = library.line.calls.all.count
        try await screen.checkWork(.openPersonEditor, activating: .button("Edit…"))
        XCTAssertNotNil(screen.find(.button("Browse sources…")))
        XCTAssertNotNil(screen.find(.text("Name")))
        XCTAssertNotNil(screen.find(.text("Bio")))
        XCTAssertNotNil(screen.find(.text("Links")))
        XCTAssertEqual(
            library.line.calls.all.dropFirst(before)
                .filter { $0.name == "subscribePersonEditText" },
            [RecordedCall("subscribePersonEditText")]
        )
        assertCall("personEditText.setId", Fixture.artistId + ", nil", in: library)
        assertCall("subscribePersonPictures", Fixture.artistId, in: library)
    }

    func testMoreShowsEditAndMerge() async throws {
        let (_, screen) = try await artistPage()
        try await screen.checkWork(.openPersonOptions) {
            try await screen.tap(Self.options)
        }
        XCTAssertNotNil(screen.find(.button("Edit…")))
        XCTAssertNotNil(screen.find(.button("Merge…")))
        try await screen.closeMenu()
    }

    func testMoreUnderTheBioExpandsTheText() async throws {
        let (_, screen) = try await artistPage()
        let more = try XCTUnwrap(screen.all(Self.options).max { $0.frame.minY < $1.frame.minY })
        let shortHeight = try XCTUnwrap(screen.find(.text(Fixture.bio.text))).frame.height
        try await screen.checkWork(.expandPersonBio) {
            try await screen.activate(more)
        }
        let fullHeight = try XCTUnwrap(screen.find(.text(Fixture.bio.text))).frame.height
        XCTAssertGreaterThan(fullHeight, shortHeight)
    }
}

extension PersonPageTests {
    @objc
    func testBrowseSourcesShowsKeptPicturesAndCommons() async throws {
        let (library, screen) = try await editor(.throughMore)
        try await screen.checkWork(.openPersonPictures, setupIsSettled: true) {
            try await screen.tap(.button("Browse sources…"))
        }
        XCTAssertNotNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.any(starting: "Kept")))
        XCTAssertNotNil(screen.find(.button(containing: "Wikimedia Commons")))
        assertCall("subscribePersonSourcePictures", Fixture.artistId, in: library)
    }

    @objc
    func testTappingACommonsPictureOpensTheViewer() async throws {
        let (library, screen) = try await editor(.throughMore)
        try await openPictures(on: screen)
        try await screen.checkWork(
            .viewSourcePersonPicture,
            activating: .button(containing: "Wikimedia Commons")
        )
        XCTAssertNotNil(screen.find(.button("Keep")))
        XCTAssertNotNil(screen.find(.button("Close")))
        XCTAssertNil(screen.find(.any(starting: "Data provided by Discogs.")))
        assertCall(
            "subscribeSourcePictureKept",
            Fixture.artistId + ", " + Fixture.sourceAddress,
            in: library
        )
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

        try await screen.checkWork(.openDiscogsPageFromPersonPictures) {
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

    @objc
    func testDoneReturnsFromPicturesToTheEditor() async throws {
        let (_, screen) = try await editor()
        try await openPictures(on: screen)
        try await screen.checkWork(.closePersonPictures) {
            try await screen.tap(.button("Done"))
        }
        XCTAssertNotNil(screen.find(.button("Save")))
        XCTAssertNotNil(screen.find(.button("Browse sources…")))
    }

    @objc
    func testTappingAKeptPictureOpensItsViewer() async throws {
        let (library, screen) = try await editor(.throughMore)
        try await openPictures(on: screen)
        let kept = try XCTUnwrap(screen.all(.button("Kept in your library")).last)
        try await screen.checkWork(.viewKeptPersonPicture) {
            try await screen.activate(kept)
        }
        XCTAssertEqual(screen.find(.button("Use as main"))?.isEnabled, true)
        XCTAssertNotNil(screen.find(.button("Remove")))
        assertCall("subscribePersonPicture", Fixture.artistId + ", stage-portrait", in: library)
    }

    @objc
    func testCloseReturnsFromThePictureViewerToPictures() async throws {
        let (_, screen) = try await editor()
        try await openPictures(on: screen)
        try await screen.tap(.button(containing: "Wikimedia Commons"))
        try await screen.checkWork(.closePersonPictureViewer) {
            try await screen.tap(.button("Close"))
        }
        XCTAssertNotNil(screen.find(.button("Done")))
        XCTAssertNil(screen.find(.button("Keep")))
    }

    @objc
    func testKeepChangesTheSourcesButtonToKept() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        try await screen.tap(.button(containing: "Wikimedia Commons"))
        try await screen.checkWork(.keepSourcePersonPicture) {
            try await screen.tap(.button("Keep"))
        }
        XCTAssertEqual(screen.find(.button("Kept"))?.isEnabled, false)
        assertCall(
            "keepPersonSourcePicture",
            Fixture.artistId + ", " + Fixture.sourceAddress,
            in: library
        )
    }

    @objc
    func testRemoveReturnsToPicturesWithoutTheRemovedTile() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        try await openSecondKeptPicture(on: screen)
        // The editor under the viewer has a Remove for each other name, and
        // the viewer's is the last.
        let remove = try XCTUnwrap(screen.all(.button("Remove")).last)
        try await screen.checkWork(.removeKeptPersonPicture) {
            try await screen.activate(remove)
        }
        XCTAssertEqual(screen.all(.button("Kept in your library")).count, 1)
        assertCall("removePersonPicture", Fixture.artistId + ", stage-portrait", in: library)
    }

    @objc
    func testUseAsMainMarksThePictureAsTheMainOne() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        try await openSecondKeptPicture(on: screen)
        try await screen.checkWork(.setMainPersonPicture) {
            try await screen.tap(.button("Use as main"))
        }
        XCTAssertNotNil(screen.find(.button("Done")))
        assertCall("setMainPersonPicture", Fixture.artistId + ", stage-portrait", in: library)
        try await openSecondKeptPicture(on: screen)
        XCTAssertEqual(screen.find(.button("Use as main"))?.isEnabled, false)
    }
    private func openPictures(on screen: HostedScreen) async throws {
        try await screen.tap(.button("Browse sources…"))
        try await screen.untilSettled()
    }

    private func openSecondKeptPicture(on screen: HostedScreen) async throws {
        let kept = try XCTUnwrap(screen.all(.button("Kept in your library")).last)
        try await screen.activate(kept)
        try await screen.untilSettled()
    }
}

extension PersonPageTests {
    @objc
    func testMergeOpensTheFinderWithTheNameFieldFocused() async throws {
        let (library, screen) = try await artistPage()
        try await screen.tap(Self.options)
        try await screen.checkWork(.openPersonMerge, activating: .button("Merge…"))
        XCTAssertNotNil(screen.find(.any(starting: "Merge " + Fixture.artist)))
        XCTAssertTrue(screen.hasFocusedTextField)
        let list = BridgePeopleList.personMerge(personId: Fixture.artistId, text: "")
        assertCall("people.subscribeListCount", "\(list)", in: library)
        assertCall("people.subscribeListView", "\(list), 0, 0", in: library)
    }

    @objc
    func testTypingInMergeListsMatchingPeople() async throws {
        let (library, screen) = try await mergeFinder()
        try await screen.checkWork(.findPersonToMerge, setupIsSettled: true) {
            try await screen.type("Rellun")
        }
        XCTAssertNotNil(screen.find(Self.mergeCandidate))
        XCTAssertNil(screen.find(.button(starting: Fixture.artist)))
        let list = BridgePeopleList.personMerge(personId: Fixture.artistId, text: "Rellun")
        assertCall("people.subscribeListCount", "\(list)", in: library)
    }

    @objc
    func testPickingAPersonInMergeShowsThePreviewAndNameChoice() async throws {
        let (library, screen) = try await mergeFinder()
        try await screen.type("Rellun")
        try await screen.checkWork(.previewPersonMerge) {
            try await screen.tap(Self.mergeCandidate)
        }
        XCTAssertNotNil(screen.find(.any(containing: "Which name does the page keep?")))
        XCTAssertNotNil(screen.find(.button("Merge")))
        assertCall("subscribeMergePreview", Fixture.artistId + ", " + Fixture.memberId, in: library)
    }

    @objc
    func testCancelLeavesTheMergeFinderWithoutMerging() async throws {
        let (library, screen) = try await mergeFinder(.throughMore)
        try await screen.checkWork(
            .cancelPersonMerge,
            activating: .button("Cancel"),
            setupIsSettled: true
        )
        XCTAssertNil(screen.find(.field("Name")))
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "mergePeople" })
    }

    @objc
    func testChoosingTheOtherNameSelectsItInTheMergePreview() async throws {
        let (_, screen) = try await mergePreview()
        try await screen.checkWork(.choosePersonMergeName) {
            try await screen.tap(.button(Fixture.member))
        }
        XCTAssertEqual(screen.find(.button(Fixture.member))?.isSelected, true)
    }

    @objc
    func testConfirmingMergeShowsTheMergedPersonUnderTheChosenName() async throws {
        let (library, screen) = try await mergePreview(.throughMore)
        try await screen.tap(.button(Fixture.member))
        try await screen.checkWork(.confirmPersonMerge) {
            try await screen.tap(.button("Merge"))
        }
        XCTAssertNotNil(screen.find(.text(Fixture.member)))
        XCTAssertNil(screen.find(.button("Merge")))
        assertCall(
            "mergePeople",
            Fixture.artistId + ", " + Fixture.memberId + ", other",
            in: library
        )
    }

    @objc
    func testCancellingTheMergePreviewReturnsToTheFinder() async throws {
        let (library, screen) = try await mergePreview()
        try await screen.checkWork(.backToPersonMergeFinder) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertNotNil(screen.find(.field("Name")))
        XCTAssertNil(screen.find(.button("Merge")))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "mergePeople" })
    }
    /// The merge sheet, over an empty screen of the fake library, or over the artist's
    /// page through its More menu, which takes a turn of the Mac's
    /// foreground.
    private func mergeFinder(_ reach: SheetReach = .overEmptyScreen) async throws
        -> (FakeLibrary, HostedScreen)
    {
        switch reach {
        case .overEmptyScreen:
            let library = fakeLibrary()
            let screen = try await HostedScreen.fakeSheet(
                PersonMergeSheet(personId: Fixture.artistId, name: Fixture.artist),
                in: library,
                for: self
            )
            try await screen.untilSettled("the merge finder to show") {
                screen.find(.field("Name")) != nil
            }
            return (library, screen)
        case .throughMore:
            let (library, screen) = try await artistPage()
            try await screen.tap(Self.options)
            try await screen.tap(.button("Merge…"))
            try await screen.untilSettled()
            return (library, screen)
        }
    }

    private func mergePreview(_ reach: SheetReach = .overEmptyScreen) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let (library, screen) = try await mergeFinder(reach)
        try await screen.type("Rellun")
        try await screen.untilSettled()
        try await screen.tap(Self.mergeCandidate)
        try await screen.untilSettled()
        return (library, screen)
    }
}

extension PersonPageTests {
    private static let personGone = HostedQuery.text(
        "This person is not in your library anymore."
    )

    @objc
    func testAPersonWhoLeavesTheLibrarySaysSo() async throws {
        let (library, screen) = try await artistPage()
        let over = try await screen.performing(
            .leftLibrary(.openPerson),
            settling: "the person page to say that the person left the library",
            until: { screen.find(Self.personGone) != nil }
        ) {
            library.handle.fakePeople.publishHead(nil, for: Fixture.artistId)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(screen.find(Self.options))
        XCTAssertNotNil(screen.find(.button("Artists")))
    }

    @objc
    func testAWorkThatLeavesTheLibrarySaysSo() async throws {
        let (library, screen) = try await composerPage()
        try await screen.tap(.button(starting: Fixture.work.title))
        try await screen.untilSettled()
        let part = HostedQuery.button(starting: AlbumPageFixture.part.title)
        XCTAssertNotNil(screen.find(part))
        let gone = HostedQuery.text("This work is not in your library anymore.")
        let over = try await screen.performing(
            .leftLibrary(.openWork),
            settling: "the work page to say that the work left the library",
            until: { screen.find(gone) != nil }
        ) {
            library.handle.fakePeople.removeWorkFromLibrary(Fixture.work.workId)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(screen.find(part))
        XCTAssertNotNil(screen.find(.button("Back")))
    }

    @objc
    func testAWholeListSaysThatItsPersonLeftTheLibrary() async throws {
        let (library, screen) = try await artistPage(page: Fixture.artistWithAlbums)
        try await screen.tap(.button(starting: "See all"))
        try await screen.untilSettled()
        let lastAlbum = HostedQuery.button(starting: Fixture.wholeListAlbum.album.title)
        XCTAssertNotNil(screen.find(lastAlbum))
        let over = try await screen.performing(
            .leftLibrary(.personUnderWholeList),
            settling: "the whole list to say that the person left the library",
            until: { screen.find(Self.personGone) != nil }
        ) {
            library.handle.fakePeople.publishHead(nil, for: Fixture.artistId)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(screen.find(lastAlbum))
        XCTAssertNil(screen.find(.any(containing: "Albums · ")))
        XCTAssertNotNil(screen.find(.button("Back")))
    }

    @objc
    func testTheEditorClosesWhenItsPersonLeavesTheLibrary() async throws {
        let (library, screen) = try await editor(.throughMore)
        XCTAssertNotNil(screen.find(.button("Save")))
        let over = try await screen.performing(
            .leftLibrary(.personUnderEditor),
            settling: "the editor to close over the page that says the person left",
            until: { screen.find(Self.personGone) != nil && screen.find(.button("Save")) == nil }
        ) {
            library.handle.fakePeople.publishHead(nil, for: Fixture.artistId)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}

/// How a case reaches the editor or the merge sheet: over an empty screen,
/// when its steps stay in the sheet, or through the page's More menu, when
/// they check the page under it, read the person's header that the page
/// reads, or count a step that opens a sheet over the editor, which runs
/// more bodies over an empty screen than over the page.
private enum SheetReach {
    case overEmptyScreen
    case throughMore
}

extension PersonPageTests {
    /// The library's people list of `view`, which the library opens on, so
    /// that the case opens no menu to reach it, once it shows `row`.
    private func peopleList(
        _ view: LibraryView,
        showing row: HostedQuery,
        artist: FakePerson = Fixture.artistPage,
        composer: FakePerson = Fixture.composerPage,
        openURL: (@MainActor (URL) -> Void)? = nil,
        debounceClock: ManualClock? = nil
    ) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let library = fakeLibrary(artist: artist, composer: composer)
        let screen = try await HostedScreen.fakeLibrary(
            library,
            on: view,
            showing: row,
            openURL: openURL,
            debounceClock: debounceClock,
            for: self
        )
        return (library, screen)
    }

    /// `page`'s artist page, which a tap on its row in the Artists list
    /// opens.
    private func artistPage(
        page: FakePerson = Fixture.artistPage,
        openURL: (@MainActor (URL) -> Void)? = nil,
        debounceClock: ManualClock? = nil
    ) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let (library, screen) = try await peopleList(
            .artists,
            showing: Self.artist,
            artist: page,
            openURL: openURL,
            debounceClock: debounceClock
        )
        try await screen.tap(Self.artist)
        try await screen.untilSettled()
        return (library, screen)
    }

    /// The composer's page, which a tap on its row in the Composers list
    /// opens.
    private func composerPage() async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await peopleList(.composers, showing: Self.composer)
        try await screen.tap(Self.composer)
        try await screen.untilSettled()
        return (library, screen)
    }

    private func fakeLibrary(
        artist: FakePerson = Fixture.artistPage,
        composer: FakePerson = Fixture.composerPage,
        pictures: BridgePersonPictures = Fixture.pictures,
        sourcePictures: BridgePersonSourcePictures = Fixture.sources
    ) -> FakeLibrary {
        var editedArtist = artist
        editedArtist.pictures = pictures
        editedArtist.sourcePictures = sourcePictures
        return FakeLibrary(
            handle: FakeAppHandle(
                albumRows: Fixture.listedAlbums,
                albumPages: [Fixture.pageAlbum, .twelveDiscs],
                browseRows: Fixture.browse,
                people: FakePeopleState(
                    persons: [editedArtist, composer, Fixture.memberPage],
                    works: [AlbumPageFixture.workPage],
                    mergePreviews: [Fixture.mergePreview]
                ),
                mergeCandidates: ["": [], "Rellun": [Fixture.candidate]],
                personEditor: Fixture.editor()
            )
        )
    }

    /// The artist's editor, over an empty screen of the fake library, or over the
    /// artist's page through its More menu, which takes a turn of the Mac's
    /// foreground.
    private func editor(_ reach: SheetReach = .overEmptyScreen, debounceClock: ManualClock? = nil)
        async throws -> (FakeLibrary, HostedScreen)
    {
        switch reach {
        case .overEmptyScreen:
            let library = fakeLibrary()
            let screen = try await HostedScreen.fakeSheet(
                IosLibraryPersonEdit(head: Fixture.artistPage.head),
                in: library,
                debounceClock: debounceClock,
                for: self
            )
            try await screen.untilSettled("the editor to show") {
                screen.find(.button("Browse sources…")) != nil
            }
            return (library, screen)
        case .throughMore:
            let (library, screen) = try await artistPage(debounceClock: debounceClock)
            try await screen.tap(Self.options)
            try await screen.tap(.button("Edit…"))
            try await screen.untilSettled()
            return (library, screen)
        }
    }
    private func assertCall(
        _ name: String,
        _ arguments: String,
        in library: FakeLibrary,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        XCTAssertTrue(
            library.line.calls.all.contains(RecordedCall(name, arguments)),
            "Expected \(name) with \(arguments). The app called \(library.line.calls.all).",
            file: file,
            line: line
        )
    }
}

extension PersonPageTests {
    @objc
    func testCancelClosesTheEditorWithoutWriting() async throws {
        let (library, screen) = try await editor(.throughMore)
        try await screen.checkWork(.cancelPersonEdit, setupIsSettled: true) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertNil(screen.find(.button("Save")))
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "editPerson" })
    }

    @objc
    func testChoosingALanguageShowsItsBio() async throws {
        let (library, screen) = try await editor()
        try await screen.checkWork(.changePersonEditLanguage, setupIsSettled: true) {
            try await screen.tap(.button("Svenska"))
        }
        XCTAssertNotNil(screen.find(.any(starting: "En ensemble från norra kusten.")))
        let request = BridgePersonEditTextRequest(personId: Fixture.artistId, language: "sv")
        assertCall(
            "personEditText.setId",
            "\(request.personId), \(request.language ?? "nil")",
            in: library
        )
    }

    @objc
    func testOpeningTheNameSourceMenuShowsTheCatalogName() async throws {
        try await checkSourceMenu(.openPersonNameSources, field: 0, value: Fixture.revisedName)
    }

    @objc
    func testPickingANameSourceFillsTheNameField() async throws {
        try await checkSourcePick(
            .pickPersonNameSource,
            field: 0,
            choice: .button(containing: Fixture.revisedName),
            result: .text(Fixture.revisedName)
        )
    }

    @objc
    func testOpeningTheBioSourceMenuShowsTheCatalogBio() async throws {
        try await checkSourceMenu(.openPersonBioSources, field: 1, value: Fixture.sourceBio)
    }

    @objc
    func testPickingABioSourceFillsTheBioField() async throws {
        try await checkSourcePick(
            .pickPersonBioSource,
            field: 1,
            choice: .button(containing: Fixture.sourceBio),
            result: .text(Fixture.sourceBio)
        )
    }

    @objc
    func testOpeningTheLinksSourceMenuShowsTheCatalogLinks() async throws {
        try await checkSourceMenu(.openPersonLinkSources, field: 2, value: Fixture.website.url)
    }

    @objc
    func testPickingALinksSourceFillsTheLinksField() async throws {
        try await checkSourcePick(
            .pickPersonLinkSource,
            field: 2,
            choice: .button(starting: "MusicBrainz"),
            result: .text(Fixture.website.url)
        )
    }

    @objc
    func testTypingAnotherNameEnablesAdd() async throws {
        let (_, screen) = try await editor()
        let add = HostedQuery.button("+ Add")
        XCTAssertEqual(screen.find(add)?.isEnabled, false)
        try await screen.focusField(.field("Another name"))
        try await screen.checkWork(.typePersonOtherName) {
            try await screen.type("B. Arvethe")
        }
        XCTAssertEqual(screen.find(add)?.isEnabled, true)
    }

    @objc
    func testAddPutsTheNewNameAmongTheOtherNames() async throws {
        let (_, screen) = try await editor()
        try await screen.type("B. Arvethe", into: .field("Another name"))
        try await screen.checkWork(.addPersonOtherName) {
            try await screen.tap(.button("+ Add"))
        }
        XCTAssertTrue(screen.all(.field("Other name")).contains { $0.value == "B. Arvethe" })
    }

    @objc
    func testRemoveTakesTheOtherNameOutOfTheDraft() async throws {
        let (_, screen) = try await editor()
        try await screen.checkWork(.removePersonOtherName) {
            try await screen.tap(.button("Remove"))
        }
        XCTAssertNil(screen.find(.field("Other name")))
        XCTAssertEqual(screen.find(.button("Save"))?.isEnabled, true)
    }

    @objc
    func testReplacingAnOtherNameUpdatesTheDraft() async throws {
        let (_, screen) = try await editor()
        try await screen.focusField(.field("Other name"))
        try await screen.checkWork(.renamePersonOtherName) {
            try await screen.replaceText(in: .field("Other name"), with: "Arvethe Three")
        }
        XCTAssertEqual(screen.find(.field("Other name"))?.value, "Arvethe Three")
        XCTAssertEqual(screen.find(.button("Save"))?.isEnabled, true)
    }

    @objc
    func testLinkMusicBrainzStartsASearchForThePersonsName() async throws {
        let (library, screen) = try await editor(.throughMore)
        try await screen.checkWork(.openPersonCatalogSearch) {
            try await openLink(on: screen)
        }
        XCTAssertEqual(screen.find(.field("Name"))?.value, Fixture.artist)
        assertCall("subscribeCatalogArtistSearch", "musicBrainz, " + Fixture.artist, in: library)
    }

    @objc
    func testEditingTheCatalogQueryShowsItsMatch() async throws {
        let clock = ManualClock()
        let (library, screen) = try await editor(debounceClock: clock)
        try await openLink(on: screen)
        try await screen.untilSettled()
        try await screen.focusField(.field("Name"))
        try await screen.checkWork(.typePersonCatalogSearch) {
            try await typeCatalogQuery(on: screen, clock: clock)
        }
        XCTAssertNotNil(screen.find(.button(starting: Fixture.catalogName)))
        assertCall("subscribeCatalogArtistSearch", "musicBrainz, Arvethe", in: library)
    }

    @objc
    func testLinkDiscogsShowsThatThePhoneNeedsAKey() async throws {
        let (library, screen) = try await editor(.throughMore)
        try await screen.checkWork(.openPersonDiscogsSearch) {
            try await screen.tap(.button("Link Discogs…"))
        }
        XCTAssertNotNil(screen.find(.text("Needs a key")))
        assertCall("subscribeCatalogArtistSearch", "discogs, " + Fixture.artist, in: library)
    }

    @objc
    func testPickingACatalogMatchLinksItsRecord() async throws {
        let clock = ManualClock()
        let (library, screen) = try await editor(.throughMore, debounceClock: clock)
        try await openLink(on: screen)
        try await screen.untilSettled()
        try await typeCatalogQuery(on: screen, clock: clock)
        try await screen.untilSettled()
        try await screen.checkWork(
            .pickPersonCatalogRecord,
            activating: .button(starting: Fixture.catalogName)
        )
        XCTAssertNotNil(screen.find(.any(containing: Fixture.catalogRecord.recordId)))
        XCTAssertNil(screen.find(.button("Link MusicBrainz…")))
        XCTAssertNil(screen.find(.button("Unlink")))
        assertCall(
            "linkPersonCatalogRecord",
            Fixture.artistId + ", musicBrainz, " + Fixture.catalogRecord.recordId,
            in: library
        )
    }

    @objc
    func testSaveShowsTheNewNameOnTheArtistPage() async throws {
        let (library, screen) = try await editor(.throughMore)
        try await openNameSources(on: screen)
        try await screen.tap(.button(containing: Fixture.revisedName))
        try await screen.checkWork(.savePersonEdit) { try await screen.tap(.button("Save")) }
        XCTAssertNil(screen.find(.button("Save")))
        XCTAssertNotNil(screen.find(.text(Fixture.revisedName)))
        let call = try XCTUnwrap(library.line.calls.all.last { $0.name == "editPerson" })
        XCTAssertTrue(call.arguments.contains(Fixture.revisedName))
    }

    private func checkSourceMenu(_ action: Interaction, field: Int, value: String) async throws {
        let (library, screen) = try await editor()
        let buttons = screen.all(.button("Source"))
        let source = try XCTUnwrap(buttons.indices.contains(field) ? buttons[field] : nil)
        try await screen.checkWork(action) { try await screen.activate(source) }
        XCTAssertNotNil(screen.find(.button(containing: value)))
        assertCall("subscribePersonSourceMenus", Fixture.artistId + ", en", in: library)
    }

    private func checkSourcePick(
        _ action: Interaction,
        field: Int,
        choice: HostedQuery,
        result: HostedQuery
    ) async throws {
        let (_, screen) = try await editor()
        let buttons = screen.all(.button("Source"))
        let source = try XCTUnwrap(buttons.indices.contains(field) ? buttons[field] : nil)
        try await screen.activate(source)
        try await screen.checkWork(action) { try await screen.tap(choice) }
        XCTAssertNotNil(screen.find(result))
        XCTAssertEqual(screen.find(.button("Save"))?.isEnabled, true)
    }

    private func openLink(on screen: HostedScreen) async throws {
        try await screen.tap(.button("Link MusicBrainz…"))
    }

    private func typeCatalogQuery(on screen: HostedScreen, clock: ManualClock) async throws {
        try await screen.replaceText(in: .field("Name"), with: "Arvethe")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(300))
    }

    private func openNameSources(on screen: HostedScreen) async throws {
        let source = try XCTUnwrap(screen.all(.button("Source")).first)
        try await screen.activate(source)
        try await screen.untilSettled()
    }
}

/// The photos the person picks with Add picture….
final class PickedPicturesTests: XCTestCase {
    /// A photo picked while the one before it still loads is kept, and so is
    /// the one before it.
    @MainActor
    func testASecondPickKeepsThePhotoPickedBeforeItToo() async {
        let kept = expectation(description: "both photos are kept")
        kept.expectedFulfillmentCount = 2
        let writes = PersonWrites(keepPicture: { _, _ in
            kept.fulfill()
            return "picture"
        })
        let messages = SessionMessages()
        let (slow, finishSlow) = AsyncStream.makeStream(of: Data.self)
        PickedPictures.keep(
            of: "person",
            reading: {
                for await bytes in slow { return bytes }
                return nil
            },
            writes: writes,
            messages: messages,
            counting: nil
        )
        PickedPictures.keep(
            of: "person",
            reading: { Data([2]) },
            writes: writes,
            messages: messages,
            counting: nil
        )
        finishSlow.yield(Data([1]))
        await fulfillment(of: [kept], timeout: 5)
    }
}
