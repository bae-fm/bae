import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import baeAppTestSupport

@MainActor
final class PersonPageTests: XCTestCase {
    private typealias Fixture = PersonPageFixture
    private static let artist = HostedQuery.button(starting: Fixture.artist)
    private static let composer = HostedQuery.button(starting: Fixture.composer)
    private static let options = HostedQuery.button("More")
    private static let mergeCandidate = HostedQuery.button(containing: Fixture.member + ", Members")

    func testAnArtistRowOpensTheArtistPage() async throws {
        let (library, screen) = try await peopleList("Artists", artist: Fixture.artistWithAlbums)
        try await tap(Self.artist, counting: .openListedArtist, on: screen)
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertNotNil(screen.find(.button("Artists")))
        XCTAssertNotNil(screen.find(.button(starting: Fixture.pageAlbum.album.title)))
        assertCall("personHead.setId", Fixture.artistId, in: library)
    }

    func testAComposerRowOpensTheComposerPage() async throws {
        let (library, screen) = try await peopleList("Composers", composer: Fixture.composerHeader)
        try await tap(Self.composer, counting: .openListedComposer, on: screen)
        XCTAssertNotNil(screen.find(.text(Fixture.composer)))
        XCTAssertNotNil(screen.find(.button("Composers")))
        assertCall("personHead.setId", Fixture.composerId, in: library)
    }

    func testSeeAllShowsTheAlbumsOmittedFromTheArtistPage() async throws {
        let (_, screen) = try await artistPage(page: Fixture.artistWithAlbums)
        let lastAlbum = HostedQuery.button(starting: Fixture.wholeListAlbum.album.title)
        XCTAssertNil(screen.find(lastAlbum))
        try await tap(.button(starting: "See all"), counting: .seeAllPersonAlbums, on: screen)
        XCTAssertNotNil(screen.find(.any(containing: "Albums · " + Fixture.artist)))
        XCTAssertNotNil(screen.find(lastAlbum))
    }

    func testBackFromTheWholeListReturnsToTheArtist() async throws {
        let (_, screen) = try await artistPage(page: Fixture.artistWithAlbums)
        try await screen.tap(.button(starting: "See all"))
        try await screen.untilSettled()
        try await tap(.button("Back"), counting: .closePersonSection, on: screen)
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertNotNil(screen.find(.button(starting: "See all")))
    }

    func testAnAlbumRowOnTheArtistPageOpensTheAlbum() async throws {
        let (library, screen) = try await artistPage(page: Fixture.artistWithAlbums)
        try await tap(
            .button(starting: Fixture.pageAlbum.album.title),
            counting: .openAlbumFromPerson,
            on: screen
        )
        XCTAssertNotNil(screen.find(.button("Album options")))
        XCTAssertNotNil(screen.find(.button(containing: AlbumPageFixture.trackTitle)))
        assertCall("albumHead.setId", Fixture.pageAlbum.album.id, in: library)
    }

    func testAMemberRowOpensTheMemberPage() async throws {
        let (library, screen) = try await artistPage()
        try await tap(.button(starting: Fixture.member), counting: .openBandMember, on: screen)
        XCTAssertNotNil(screen.find(.text(Fixture.member)))
        assertCall("personHead.setId", Fixture.memberId, in: library)
    }

    func testAWorkRowOpensTheWorkPage() async throws {
        let (library, screen) = try await composerPage()
        try await interaction(.openWorkFromPerson, on: screen) {
            try await screen.tap(.button(starting: Fixture.work.title))
        }
        XCTAssertNotNil(screen.find(.button(starting: AlbumPageFixture.part.title)))
        assertCall("workHead.setId", Fixture.work.workId, in: library)
    }

    func testAWebsiteLinkAsksBeforeOpeningIt() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await interaction(.askToOpenPersonWebsite, on: screen) {
            try await screen.tap(.any(starting: "Website"))
        }
        XCTAssertNotNil(screen.find(.any(starting: "Open link?")))
        XCTAssertNotNil(screen.find(.button("Open")))
        XCTAssertTrue(opened.isEmpty)
    }

    func testAMusicBrainzLinkOpensTheCatalogWithoutAQuestion() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await interaction(.openPersonTrustedLink, on: screen) {
            try await screen.tap(.any(starting: "MusicBrainz"))
        }
        XCTAssertEqual(opened.map(\.absoluteString), [Fixture.catalogLink.url])
        XCTAssertNil(screen.find(.any(starting: "Open link?")))
    }

    func testConfirmingAWebsiteLinkOpensItsAddress() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await screen.tap(.any(starting: "Website"))
        try await interaction(.openPersonWebsite, on: screen) {
            try await screen.tap(.button("Open"))
        }
        XCTAssertEqual(opened.map(\.absoluteString), [Fixture.website.url])
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
    }

    func testCancellingAWebsiteLinkKeepsTheArtistPageOpen() async throws {
        var opened: [URL] = []
        let (_, screen) = try await artistPage { opened.append($0) }
        try await screen.tap(.any(starting: "Website"))
        try await interaction(.cancelPersonWebsite, on: screen) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertTrue(opened.isEmpty)
        XCTAssertNil(screen.find(.any(starting: "Open link?")))
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
    }

    func testAPartRowOpensTheWorkItIsPartOf() async throws {
        let (library, screen) = try await composerPage()
        try await tap(
            .button(starting: Fixture.part.title),
            counting: .openPartFromPerson,
            on: screen
        )
        XCTAssertNotNil(screen.find(.any(starting: Fixture.work.title)))
        XCTAssertNotNil(screen.find(.button(starting: AlbumPageFixture.part.title)))
        assertCall("workHead.setId", Fixture.work.workId, in: library)
    }

    func testEditShowsThePicturesFieldsAndLinkedRecords() async throws {
        let (_, screen) = try await artistPage()
        try await screen.tap(Self.options)
        try await interaction(.openPersonEditor, on: screen) {
            try await screen.tap(.button("Edit…"))
        }
        XCTAssertNotNil(screen.find(.button("Browse sources…")))
        XCTAssertNotNil(screen.find(.text("Name")))
        XCTAssertNotNil(screen.find(.text("Bio")))
        XCTAssertNotNil(screen.find(.text("Links")))
    }

    func testMoreShowsEditAndMerge() async throws {
        let (_, screen) = try await artistPage()
        try await interaction(.openPersonOptions, on: screen) {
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
        try await interaction(.expandPersonBio, on: screen) {
            try more.activate(menus: screen.menus)
        }
        let fullHeight = try XCTUnwrap(screen.find(.text(Fixture.bio.text))).frame.height
        XCTAssertGreaterThan(fullHeight, shortHeight)
    }

    func testCancelClosesTheEditorWithoutWriting() async throws {
        let (library, screen) = try await editor()
        try await interaction(.cancelPersonEdit, on: screen) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertNil(screen.find(.button("Save")))
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "editPerson" })
    }

    func testChoosingALanguageShowsItsBio() async throws {
        let (_, screen) = try await editor()
        try await interaction(.changePersonEditLanguage, on: screen) {
            try await screen.tap(.button("Svenska"))
        }
        XCTAssertNotNil(screen.find(.any(starting: "En ensemble från norra kusten.")))
    }

    func testOpeningTheNameSourceMenuShowsTheCatalogName() async throws {
        let (library, screen) = try await editor()
        let source = try XCTUnwrap(screen.all(.button("Source")).first)
        try await interaction(.openPersonNameSources, on: screen) {
            try source.activate(menus: screen.menus)
        }
        XCTAssertNotNil(screen.find(.button(containing: Fixture.revisedName)))
        assertCall("subscribePersonSourceMenus", Fixture.artistId + ", en", in: library)
    }

    func testPickingANameSourceFillsTheNameField() async throws {
        let (_, screen) = try await editor()
        try await openNameSources(on: screen)
        try await interaction(.pickPersonNameSource, on: screen) {
            try await screen.tap(.button(containing: Fixture.revisedName))
        }
        XCTAssertNotNil(screen.find(.text(Fixture.revisedName)))
        XCTAssertEqual(screen.find(.button("Save"))?.isEnabled, true)
    }

    func testOpeningTheBioSourceMenuShowsTheCatalogBio() async throws {
        try await checkSourceMenu(.openPersonBioSources, field: 1, value: Fixture.sourceBio)
    }

    func testPickingABioSourceFillsTheBioField() async throws {
        try await checkSourcePick(
            .pickPersonBioSource,
            field: 1,
            choice: .button(containing: Fixture.sourceBio),
            result: .text(Fixture.sourceBio)
        )
    }

    func testOpeningTheLinksSourceMenuShowsTheCatalogLinks() async throws {
        try await checkSourceMenu(.openPersonLinkSources, field: 2, value: Fixture.website.url)
    }

    func testPickingALinksSourceFillsTheLinksField() async throws {
        try await checkSourcePick(
            .pickPersonLinkSource,
            field: 2,
            choice: .button(starting: "MusicBrainz"),
            result: .text(Fixture.website.url)
        )
    }

    func testTypingAnotherNameEnablesAdd() async throws {
        let (_, screen) = try await editor()
        let add = HostedQuery.button("+ Add")
        XCTAssertEqual(screen.find(add)?.isEnabled, false)
        try await screen.focusField(.field("Another name"))
        try await interaction(.typePersonOtherName, on: screen) {
            try await screen.type("B. Arvethe")
        }
        XCTAssertEqual(screen.find(add)?.isEnabled, true)
    }

    func testAddPutsTheNewNameAmongTheOtherNames() async throws {
        let (_, screen) = try await editor()
        try await screen.type("B. Arvethe", into: .field("Another name"))
        try await interaction(.addPersonOtherName, on: screen) {
            try await screen.tap(.button("+ Add"))
        }
        XCTAssertTrue(screen.all(.field("Other name")).contains { $0.value == "B. Arvethe" })
    }

    func testRemoveTakesTheOtherNameOutOfTheDraft() async throws {
        let (_, screen) = try await editor()
        try await interaction(.removePersonOtherName, on: screen) {
            try await screen.tap(.button("Remove"))
        }
        XCTAssertNil(screen.find(.field("Other name")))
        XCTAssertEqual(screen.find(.button("Save"))?.isEnabled, true)
    }

    func testReplacingAnOtherNameUpdatesTheDraft() async throws {
        let (_, screen) = try await editor()
        try await screen.focusField(.field("Other name"))
        try await interaction(.renamePersonOtherName, on: screen) {
            try await screen.replaceText(in: .field("Other name"), with: "Arvethe Three")
        }
        XCTAssertEqual(screen.find(.field("Other name"))?.value, "Arvethe Three")
        XCTAssertEqual(screen.find(.button("Save"))?.isEnabled, true)
    }

    func testLinkMusicBrainzStartsASearchForThePersonsName() async throws {
        let (library, screen) = try await editor()
        try await interaction(.openPersonCatalogSearch, on: screen) {
            try await openLink(on: screen)
        }
        XCTAssertEqual(screen.find(.field("Name"))?.value, Fixture.artist)
        assertCall("subscribeCatalogArtistSearch", "musicBrainz, " + Fixture.artist, in: library)
    }

    func testEditingTheCatalogQueryShowsItsMatch() async throws {
        let (library, screen) = try await editor()
        try await openLink(on: screen)
        try await screen.focusField(.field("Name"))
        try await interaction(.typePersonCatalogSearch, on: screen) {
            try await typeCatalogQuery(on: screen, library: library)
        }
        XCTAssertNotNil(screen.find(.button(starting: Fixture.catalogName)))
    }

    func testLinkDiscogsShowsThatThePhoneNeedsAKey() async throws {
        let (library, screen) = try await editor()
        try await interaction(.openPersonDiscogsSearch, on: screen) {
            try await screen.tap(.button("Link Discogs…"))
        }
        XCTAssertNotNil(screen.find(.text("Needs a key")))
        assertCall("subscribeCatalogArtistSearch", "discogs, " + Fixture.artist, in: library)
    }

    func testPickingACatalogMatchLinksItsRecord() async throws {
        let (library, screen) = try await editor()
        try await openLink(on: screen)
        try await typeCatalogQuery(on: screen, library: library)
        try await tap(
            .button(starting: Fixture.catalogName),
            counting: .pickPersonCatalogRecord,
            on: screen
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

    func testSaveShowsTheNewNameOnTheArtistPage() async throws {
        let (library, screen) = try await editor()
        try await openNameSources(on: screen)
        try await screen.tap(.button(containing: Fixture.revisedName))
        try await interaction(.savePersonEdit, on: screen) { try await screen.tap(.button("Save")) }
        XCTAssertNil(screen.find(.button("Save")))
        XCTAssertNotNil(screen.find(.text(Fixture.revisedName)))
        let call = try XCTUnwrap(library.line.calls.all.last { $0.name == "editPerson" })
        XCTAssertTrue(call.arguments.contains(Fixture.revisedName))
    }

    func testBrowseSourcesShowsKeptPicturesAndCommons() async throws {
        let (library, screen) = try await editor()
        try await interaction(.openPersonPictures, on: screen) {
            try await screen.tap(.button("Browse sources…"))
        }
        XCTAssertNotNil(screen.find(.button("Done")))
        XCTAssertNotNil(screen.find(.any(starting: "Kept")))
        XCTAssertNotNil(screen.find(.button(containing: "Wikimedia Commons")))
        assertCall("subscribePersonSourcePictures", Fixture.artistId, in: library)
    }

    func testTappingACommonsPictureOpensTheViewer() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        try await tap(
            .button(containing: "Wikimedia Commons"),
            counting: .viewSourcePersonPicture,
            on: screen
        )
        XCTAssertNotNil(screen.find(.button("Keep")))
        XCTAssertNotNil(screen.find(.button("Close")))
        assertCall(
            "subscribeSourcePictureKept",
            Fixture.artistId + ", " + Fixture.sourceAddress,
            in: library
        )
    }

    func testDoneReturnsFromPicturesToTheEditor() async throws {
        let (_, screen) = try await editor()
        try await openPictures(on: screen)
        try await interaction(.closePersonPictures, on: screen) {
            try await screen.tap(.button("Done"))
        }
        XCTAssertNotNil(screen.find(.button("Save")))
        XCTAssertNotNil(screen.find(.button("Browse sources…")))
    }

    func testTappingAKeptPictureOpensItsViewer() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        let kept = try XCTUnwrap(screen.all(.button("Kept in your library")).last)
        try await interaction(.viewKeptPersonPicture, on: screen) {
            try kept.activate(menus: screen.menus)
        }
        XCTAssertEqual(screen.find(.button("Use as main"))?.isEnabled, true)
        XCTAssertNotNil(screen.find(.button("Remove")))
        assertCall("subscribePersonPicture", Fixture.artistId + ", stage-portrait", in: library)
    }

    func testCloseReturnsFromThePictureViewerToPictures() async throws {
        let (_, screen) = try await editor()
        try await openPictures(on: screen)
        try await screen.tap(.button(containing: "Wikimedia Commons"))
        try await interaction(.closePersonPictureViewer, on: screen) {
            try await screen.tap(.button("Close"))
        }
        XCTAssertNotNil(screen.find(.button("Done")))
        XCTAssertNil(screen.find(.button("Keep")))
    }

    func testKeepChangesTheSourcesButtonToKept() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        try await screen.tap(.button(containing: "Wikimedia Commons"))
        try await interaction(.keepSourcePersonPicture, on: screen) {
            try await screen.tap(.button("Keep"))
        }
        XCTAssertEqual(screen.find(.button("Kept"))?.isEnabled, false)
        assertCall(
            "keepPersonSourcePicture",
            Fixture.artistId + ", " + Fixture.sourceAddress,
            in: library
        )
    }

    func testRemoveReturnsToPicturesWithoutTheRemovedTile() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        try await openSecondKeptPicture(on: screen)
        try await interaction(.removeKeptPersonPicture, on: screen) {
            try await screen.tap(.button("Remove"))
        }
        XCTAssertEqual(screen.all(.button("Kept in your library")).count, 1)
        assertCall("removePersonPicture", Fixture.artistId + ", stage-portrait", in: library)
    }

    func testUseAsMainMarksThePictureAsTheMainOne() async throws {
        let (library, screen) = try await editor()
        try await openPictures(on: screen)
        try await openSecondKeptPicture(on: screen)
        try await interaction(.setMainPersonPicture, on: screen) {
            try await screen.tap(.button("Use as main"))
        }
        XCTAssertNotNil(screen.find(.button("Done")))
        assertCall("setMainPersonPicture", Fixture.artistId + ", stage-portrait", in: library)
        try await openSecondKeptPicture(on: screen)
        XCTAssertEqual(screen.find(.button("Use as main"))?.isEnabled, false)
    }

    func testMergeOpensTheFinderWithTheNameFieldFocused() async throws {
        let (_, screen) = try await artistPage()
        try await screen.tap(Self.options)
        try await interaction(.openPersonMerge, on: screen) {
            try await screen.tap(.button("Merge…"))
        }
        XCTAssertNotNil(screen.find(.any(starting: "Merge " + Fixture.artist)))
        XCTAssertTrue(screen.views(of: UITextField.self).contains { $0.isFirstResponder })
    }

    func testTypingInMergeListsMatchingPeople() async throws {
        let (_, screen) = try await mergeFinder()
        try await interaction(.findPersonToMerge, on: screen) { try await screen.type("Rellun") }
        XCTAssertNotNil(screen.find(Self.mergeCandidate))
        XCTAssertNil(screen.find(.button(starting: Fixture.artist)))
    }

    func testPickingAPersonInMergeShowsThePreviewAndNameChoice() async throws {
        let (library, screen) = try await mergeFinder()
        try await screen.type("Rellun")
        try await screen.untilSettled()
        try await interaction(.previewPersonMerge, on: screen) {
            try await screen.tap(Self.mergeCandidate)
        }
        XCTAssertNotNil(screen.find(.any(containing: "Which name does the page keep?")))
        XCTAssertNotNil(screen.find(.button("Merge")))
        assertCall("subscribeMergePreview", Fixture.artistId + ", " + Fixture.memberId, in: library)
    }

    func testCancelLeavesTheMergeFinderWithoutMerging() async throws {
        let (library, screen) = try await mergeFinder()
        try await tap(.button("Cancel"), counting: .cancelPersonMerge, on: screen)
        XCTAssertNil(screen.find(.field("Name")))
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "mergePeople" })
    }

    func testChoosingTheOtherNameSelectsItInTheMergePreview() async throws {
        let (_, screen) = try await mergePreview()
        try await interaction(.choosePersonMergeName, on: screen) {
            try await screen.tap(.button(Fixture.member))
        }
        XCTAssertEqual(screen.find(.button(Fixture.member))?.isSelected, true)
    }

    func testConfirmingMergeShowsTheMergedPersonUnderTheChosenName() async throws {
        let (library, screen) = try await mergePreview()
        try await screen.tap(.button(Fixture.member))
        try await interaction(.confirmPersonMerge, on: screen) {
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

    func testCancellingTheMergePreviewReturnsToTheFinder() async throws {
        let (library, screen) = try await mergePreview()
        try await interaction(.backToPersonMergeFinder, on: screen) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertNotNil(screen.find(.field("Name")))
        XCTAssertNil(screen.find(.button("Merge")))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "mergePeople" })
    }

    private func peopleList(
        _ view: String,
        artist: FakePerson = Fixture.artistPage,
        composer: FakePerson = Fixture.composerPage,
        openURL: (@MainActor (URL) -> Void)? = nil
    ) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: Fixture.listedAlbums,
                albumPages: [Fixture.pageAlbum, .twelveDiscs],
                browseRows: Fixture.browse,
                people: FakePeopleState(persons: [artist, composer, Fixture.memberPage]),
                workPages: [AlbumPageFixture.workPage],
                mergeCandidates: ["Rellun": [Fixture.candidate]],
                personEditor: Fixture.editor()
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: Fixture.pageAlbum.album.title,
            openURL: openURL,
            for: self
        )
        try await screen.tap(.button("Albums"))
        try await screen.tap(.button(view))
        try await screen.untilSettled()
        return (library, screen)
    }

    private func artistPage(
        page: FakePerson = Fixture.artistPage,
        openURL: (@MainActor (URL) -> Void)? = nil
    ) async throws
        -> (FakeLibrary, HostedScreen)
    {
        let (library, screen) = try await peopleList("Artists", artist: page, openURL: openURL)
        try await screen.tap(Self.artist)
        try await screen.untilSettled()
        return (library, screen)
    }

    private func composerPage() async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await peopleList("Composers")
        try await screen.tap(Self.composer)
        try await screen.untilSettled()
        return (library, screen)
    }

    private func editor() async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await artistPage()
        try await screen.tap(Self.options)
        try await screen.tap(.button("Edit…"))
        try await screen.untilSettled()
        return (library, screen)
    }

    private func mergeFinder() async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await artistPage()
        try await screen.tap(Self.options)
        try await screen.tap(.button("Merge…"))
        try await screen.untilSettled()
        return (library, screen)
    }

    private func mergePreview() async throws -> (FakeLibrary, HostedScreen) {
        let (library, screen) = try await mergeFinder()
        try await screen.type("Rellun")
        try await screen.untilSettled()
        try await screen.tap(Self.mergeCandidate)
        try await screen.untilSettled()
        return (library, screen)
    }

    private func checkSourceMenu(_ action: Interaction, field: Int, value: String) async throws {
        let (library, screen) = try await editor()
        let buttons = screen.all(.button("Source"))
        let source = try XCTUnwrap(buttons.indices.contains(field) ? buttons[field] : nil)
        try await interaction(action, on: screen) { try source.activate(menus: screen.menus) }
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
        try source.activate(menus: screen.menus)
        try await screen.untilSettled()
        try await interaction(action, on: screen) { try await screen.tap(choice) }
        XCTAssertNotNil(screen.find(result))
        XCTAssertEqual(screen.find(.button("Save"))?.isEnabled, true)
    }

    private func openLink(on screen: HostedScreen) async throws {
        try await screen.tap(.button("Link MusicBrainz…"))
        try await screen.untilSettled()
    }

    private func typeCatalogQuery(on screen: HostedScreen, library: FakeLibrary) async throws {
        try await screen.replaceText(in: .field("Name"), with: "Arvethe")
        try await screen.untilSettled("the catalog to search for Arvethe") {
            library.line.calls.all.contains(
                RecordedCall("subscribeCatalogArtistSearch", "musicBrainz, Arvethe")
            )
        }
    }

    private func openNameSources(on screen: HostedScreen) async throws {
        let source = try XCTUnwrap(screen.all(.button("Source")).first)
        try source.activate(menus: screen.menus)
        try await screen.untilSettled()
    }

    private func openPictures(on screen: HostedScreen) async throws {
        try await screen.tap(.button("Browse sources…"))
        try await screen.untilSettled()
    }

    private func openSecondKeptPicture(on screen: HostedScreen) async throws {
        let kept = try XCTUnwrap(screen.all(.button("Kept in your library")).last)
        try kept.activate(menus: screen.menus)
        try await screen.untilSettled()
    }

    private func tap(
        _ control: HostedQuery,
        counting action: Interaction,
        on screen: HostedScreen,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        let target = try await screen.element(control, file: file, line: line)
        try await interaction(action, on: screen, file: file, line: line) {
            try await screen.activate(target)
        }
    }

    private func interaction(
        _ action: Interaction,
        on screen: HostedScreen,
        file: StaticString = #filePath,
        line: UInt = #line,
        perform: () async throws -> Void
    ) async throws {
        try await screen.untilSettled()
        let exceeded = try await screen.counting(String(describing: action)) {
            try await perform()
            try await screen.untilSettled()
            return WorkBudgets.overBudget(action, counter: screen.work)
        }
        XCTAssertTrue(exceeded.isEmpty, exceeded.joined(separator: "\n"), file: file, line: line)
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
