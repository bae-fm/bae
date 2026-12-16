import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import baeAppTestSupport
@testable import IosComponents

@MainActor
final class AlbumPageTests: XCTestCase {
    private static let album = AlbumPageFixture.album
    private static let tile = HostedQuery.button("Lantern Survey, Ternlow Quartet")
    private static let options = HostedQuery.button("Album options")
    private static let track = HostedQuery.button(containing: AlbumPageFixture.trackTitle)
    private static let ratingTarget = BridgeRatingTarget.album(id: album.id)

    func testVoiceOverReadsTheBackButtonBeforeAlbumOptions() async throws {
        let (_, screen) = try await albumScreen()
        let labels = screen.all(.button(starting: "")).map(\.label)
        let back = try XCTUnwrap(labels.firstIndex(of: "Albums"), "\(labels)")
        let options = try XCTUnwrap(labels.firstIndex(of: "Album options"), "\(labels)")
        XCTAssertLessThan(back, options, "\(labels)")
    }

    func testAlbumOptionsShowsTheReleaseActions() async throws {
        let (_, screen) = try await albumScreen()
        try await interaction(.openAlbumOptions, on: screen) {
            try await screen.tap(Self.options)
        }
        let actions = ["Shuffle", "Play next", "Add to queue", "Rate", "Delete album…"]
        XCTAssertEqual(screen.elements.map(\.label).filter(actions.contains), actions)
        try await screen.closeMenu()
    }

    func testPlayShowsTheFirstTrackInTheMiniPlayer() async throws {
        try await checkPlay(.playAlbum, control: .button("Play"))
    }

    func testShuffleShowsThePlayingTrackInTheMiniPlayer() async throws {
        try await checkPlay(.shuffleAlbum, control: .button("Shuffle"), shuffle: true)
    }

    func testTappingATrackShowsItInTheMiniPlayer() async throws {
        try await checkPlay(.playAlbumTrack, control: Self.track, fromTrack: true)
    }

    func testTheTrackPlayActionShowsThePlayingTrack() async throws {
        try await checkPlay(
            .playTrackFromAlbumMenu,
            control: Self.track,
            fromTrack: true,
            trackAction: "Play"
        )
    }

    func testAlbumPlayNextShowsHowManyTracksItAdded() async throws {
        try await checkQueue(.playAlbumNext, item: "Play next", call: "addNext")
    }

    func testAlbumAddToQueueShowsHowManyTracksItAdded() async throws {
        try await checkQueue(.addAlbumToQueue, item: "Add to queue", call: "addToQueue")
    }

    func testTrackPlayNextShowsThatItAddedOneTrack() async throws {
        try await checkQueue(
            .playAlbumTrackNext,
            item: "Play next",
            call: "addNext",
            trackOnly: true
        )
    }

    func testTrackAddToQueueShowsThatItAddedOneTrack() async throws {
        try await checkQueue(
            .addAlbumTrackToQueue,
            item: "Add to queue",
            call: "addToQueue",
            trackOnly: true
        )
    }

    func testHoldingATrackShowsItsMenu() async throws {
        let (_, screen) = try await albumScreen()
        try await interaction(.openAlbumTrackMenu, on: screen) {
            try await screen.openMenu(ofRow: Self.track)
        }
        for title in ["Play next", "Add to queue", "Add to playlist…", "Credits"] {
            XCTAssertNotNil(screen.find(.button(title)), title)
        }
        XCTAssertNotNil(screen.find(.button("Play")))
        XCTAssertNil(screen.find(.button("Go to album")))
        try await screen.tap(.button("Credits"))
    }

    func testTrackAddToPlaylistOpensThePlaylistSheet() async throws {
        let (_, screen) = try await albumScreen()
        try await screen.openMenu(ofRow: Self.track)
        try await interaction(.showAlbumTrackPlaylists, on: screen) {
            try await screen.tap(.button("Add to playlist…"))
        }
        XCTAssertNotNil(screen.find(.text("Add to playlist")))
        XCTAssertNotNil(screen.find(.button(starting: "New playlist")))
    }

    func testTrackCreditsShowsTheTrackAndItsCredits() async throws {
        let (library, screen) = try await albumScreen()
        try await screen.openMenu(ofRow: Self.track)
        try await interaction(.showAlbumTrackCredits, on: screen) {
            try await screen.tap(.button("Credits"))
        }
        XCTAssertNotNil(screen.find(.text("Track 1")))
        XCTAssertNotNil(screen.find(.any(starting: AlbumPageFixture.artistName)))
        assertCall("trackCredits.setId", AlbumPageFixture.trackId, in: library)
    }

    func testDoneClosesCreditsAndShowsTheAlbum() async throws {
        let (_, screen) = try await albumScreen()
        try await screen.openMenu(ofRow: Self.track)
        try await screen.tap(.button("Credits"))
        try await interaction(.closeAlbumTrackCredits, on: screen) {
            try await screen.tap(.button("Done"))
        }
        XCTAssertNil(screen.find(.text("Track 1")))
        XCTAssertNotNil(screen.find(.button("Play")))
    }

    func testRateShowsTheCurrentStarsAndClearRating() async throws {
        let (_, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(rating: .stars(mine: .four, raters: nil))]
        )
        try await screen.tap(Self.options)
        try await interaction(.openAlbumRatingChoices, on: screen) {
            try await screen.tap(.button("Rate"))
        }
        XCTAssertEqual(starRow(.four, on: screen)?.isSelected, true)
        XCTAssertNotNil(screen.find(.button("Clear rating")))
        try await screen.closeMenu()
    }

    func testChoosingFourStarsShowsTheRatingOnTheAlbum() async throws {
        let (library, screen) = try await albumScreen(
            change: .rating(.stars(mine: .four, raters: nil))
        )
        try await openRate(on: screen)
        let choice = try XCTUnwrap(starRow(.four, on: screen))
        try await interaction(.rateAlbumOnIphone, on: screen) {
            try await screen.tap(.button(choice.label))
        }
        XCTAssertNotNil(screen.find(.image("4 of 5 stars")))
        let stars: BridgeStars? = .four
        assertCall("setRating", "\(Self.ratingTarget), \(String(describing: stars))", in: library)
    }

    func testClearRatingRemovesTheStarsFromTheAlbum() async throws {
        let (library, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(rating: .stars(mine: .four, raters: nil))],
            change: .rating(.stars(mine: nil, raters: nil))
        )
        XCTAssertNotNil(screen.find(.image("4 of 5 stars")))
        try await openRate(on: screen)
        try await interaction(.clearAlbumRatingOnIphone, on: screen) {
            try await screen.tap(.button("Clear rating"))
        }
        XCTAssertNil(screen.find(.image("4 of 5 stars")))
        assertCall("setRating", "\(Self.ratingTarget), nil", in: library)
    }

    func testAddHeartShowsTheHeartOnTheAlbum() async throws {
        try await checkHeart(adding: true, interaction: .heartAlbumOnIphone)
    }

    func testRemoveHeartClearsTheHeartFromTheAlbum() async throws {
        try await checkHeart(adding: false, interaction: .unheartAlbumOnIphone)
    }

    func testCancelPinReturnsThePinActionToTheMenu() async throws {
        let (library, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(storage: AlbumPageFixture.storage(.queued))],
            change: .storage(AlbumPageFixture.storage(.available, actions: [.pin]))
        )
        try await interaction(.cancelAlbumPin, on: screen) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertNil(screen.find(.text("Queued to pin")))
        assertCall("cancelDownload", Self.album.primaryReleaseId, in: library)
        try await screen.tap(Self.options)
        _ = try await screen.element(.button("Pin"))
        try await screen.closeMenu()
    }

    func testRetryPinReplacesTheFailureWithTheQueuedStatus() async throws {
        let (library, screen) = try await albumScreen(
            pages: [
                AlbumPageFixture.page(
                    storage: AlbumPageFixture.storage(.failed(error: "The download failed."))
                )
            ],
            change: .storage(AlbumPageFixture.storage(.queued))
        )
        try await interaction(.retryAlbumPin, on: screen) {
            try await screen.tap(.button("Retry"))
        }
        XCTAssertNil(screen.find(.text("Could not pin")))
        XCTAssertNotNil(screen.find(.text("Queued to pin")))
        assertCall("retryDownload", Self.album.primaryReleaseId, in: library)
    }

    func testReleaseButtonListsBothReleases() async throws {
        let (_, screen) = try await multipleReleases()
        try await interaction(.openAlbumReleaseChoices, on: screen) {
            try await screen.tap(.button("Studio pressing"))
        }
        XCTAssertNotNil(screen.find(.button("Field pressing")))
        try await screen.closeMenu()
    }

    func testPickingAnotherReleaseShowsItsTracks() async throws {
        let (library, screen) = try await multipleReleases()
        try await screen.tap(.button("Studio pressing"))
        try await interaction(.pickAlbumRelease, on: screen) {
            try await screen.tap(.button("Field pressing"))
        }
        XCTAssertNotNil(screen.find(.button(containing: "Further Marker")))
        XCTAssertNil(screen.find(Self.track))
        let request = BridgeAlbumDetailRequest(
            albumId: Self.album.id,
            chosenReleaseId: AlbumPageFixture.alternateRelease,
            trackId: nil
        )
        XCTAssertEqual(
            library.line.calls.all.last { $0.name == "albumTrackList.setId" },
            RecordedCall("albumTrackList.setId", "\(request)")
        )
    }

    func testDeleteAlbumAsksBeforeRemovingTheAlbum() async throws {
        let (library, screen) = try await albumScreen()
        try await screen.tap(Self.options)
        try await interaction(.askToDeleteAlbumOnIphone, on: screen) {
            try await screen.tap(.button("Delete album…"))
        }
        XCTAssertNotNil(screen.find(.text("Delete this album?")))
        XCTAssertNotNil(screen.find(.button("Delete")))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "deleteAlbum" })
    }

    func testConfirmingDeleteReturnsToTheGridWithoutTheAlbum() async throws {
        let (library, screen) = try await albumScreen(change: .delete)
        try await screen.tap(Self.options)
        try await screen.tap(.button("Delete album…"))
        let confirm = try await screen.element(.button("Delete"))
        try await interaction(.deleteAlbumOnIphone, on: screen) {
            try confirm.activate(menus: screen.menus)
        }
        XCTAssertNotNil(screen.find(.text("No albums yet")))
        XCTAssertNil(screen.find(Self.tile))
        assertCall("deleteAlbum", Self.album.id, in: library)
    }

    func testAFailedDeleteKeepsTheAlbumOpenAndShowsRetry() async throws {
        let error = BridgeError.Diagnostic(
            category: .database,
            detail: "The album cannot be deleted."
        )
        let (library, screen) = try await albumScreen(change: .refuseDelete(error))
        try await screen.tap(Self.options)
        try await screen.tap(.button("Delete album…"))
        let confirm = try await screen.element(.button("Delete"))
        try await interaction(.reportAlbumDeleteFailure, on: screen) {
            try confirm.activate(menus: screen.menus)
        }
        XCTAssertNotNil(screen.find(.any(starting: "Album not deleted")))
        XCTAssertNotNil(screen.find(.button("Retry")))
        XCTAssertNotNil(screen.find(Self.options))
        assertCall("deleteAlbum", Self.album.id, in: library)
    }

    func testShowWhereItIsNamesTheDeviceThatHasTheRelease() async throws {
        let (_, screen) = try await albumScreen(
            pages: [
                AlbumPageFixture.page(
                    playability: .onOtherDevice(device: .active(name: "Studio Mac"))
                )
            ]
        )
        XCTAssertNil(screen.find(.button("Play")))
        try await interaction(.showAlbumDevice, on: screen) {
            try await screen.tap(.button("Show where it is"))
        }
        XCTAssertNotNil(screen.find(.text("Not on this device")))
        XCTAssertNotNil(screen.find(.text("On Studio Mac")))
        XCTAssertNotNil(screen.find(.button("Done")))
    }

    func testScrollingPastTheTracksShowsTheReleaseDetails() async throws {
        let (library, screen) = try await albumScreen(pages: [AlbumPageFixture.page(extended: true)]
        )
        try await interaction(.showAlbumReleaseDetails, on: screen) {
            try await screen.scroll(screen.window.bounds.height)
        }
        XCTAssertNotNil(screen.find(.any(starting: "Numbered pressing")))
        XCTAssertNotNil(screen.find(.any(starting: AlbumPageFixture.artistName)))
        assertCall("releaseDetails.setId", Self.album.primaryReleaseId, in: library)
    }

    func testACreditInTheDetailsOpensTheArtistPage() async throws {
        let (library, screen) = try await albumScreen(pages: [AlbumPageFixture.page(extended: true)]
        )
        try await showDetails(on: screen)
        try await interaction(.openArtistFromAlbumDetails, on: screen) {
            try await screen.tap(.any(starting: AlbumPageFixture.artistName))
        }
        XCTAssertNotNil(screen.find(.text(AlbumPageFixture.artistName)))
        assertCall("personHead.setId", AlbumPageFixture.artistId, in: library)
    }

    func testAPartInTheDetailsOpensTheWorkItIsPartOf() async throws {
        let (library, screen) = try await albumScreen(pages: [AlbumPageFixture.page(extended: true)]
        )
        try await showDetails(on: screen)
        try await interaction(.openWorkFromAlbumDetails, on: screen) {
            try await screen.tap(.any(starting: "Outward Traverse"))
        }
        XCTAssertNotNil(screen.find(.any(starting: AlbumPageFixture.work.title)))
        XCTAssertNotNil(screen.find(.button(starting: AlbumPageFixture.part.title)))
        assertCall("workHead.setId", AlbumPageFixture.work.workId, in: library)
    }

    func testTheCoverOpensTheGalleryOnTheSleeve() async throws {
        let (library, screen) = try await galleryAlbum()
        try await interaction(.openAlbumGallery, on: screen) {
            try await screen.tap(.button(Self.album.title))
        }
        XCTAssertNotNil(screen.find(.image("Sleeve scan")))
        XCTAssertNotNil(screen.find(.button("Close")))
        let request = BridgeReleaseGalleryRequest(
            releaseId: Self.album.primaryReleaseId,
            focus: nil
        )
        assertCall("releaseGallery.setRelease", "\(request)", in: library)
    }

    func testAGalleryThumbnailShowsTheOtherPicture() async throws {
        let (library, screen) = try await galleryAlbum()
        try await openGallery(on: screen)
        try await interaction(.pickAlbumPicture, on: screen) {
            try await screen.tap(.button("Insert scan"))
        }
        XCTAssertNotNil(screen.find(.image("Insert scan")))
        let request = BridgeReleaseGalleryRequest(
            releaseId: Self.album.primaryReleaseId,
            focus: .file(fileId: "insert")
        )
        XCTAssertEqual(
            library.line.calls.all.last { $0.name == "releaseGallery.setRelease" },
            RecordedCall("releaseGallery.setRelease", "\(request)")
        )
    }

    func testZoomingAGalleryPictureRequestsItsTiles() async throws {
        let (library, screen) = try await galleryAlbum()
        try await openGallery(on: screen)
        let picture = try XCTUnwrap(
            screen.views(of: IosZoomScrollView.self)
                .first {
                    $0.picture.accessibilityLabel == "Sleeve scan"
                }
        )
        try await interaction(.zoomAlbumPicture, on: screen) {
            picture.setZoomScale(2, animated: false)
        }
        XCTAssertGreaterThan(picture.zoomScale, picture.minimumZoomScale)
        let source = AlbumGalleryFixture.sleeve.image
        assertCall("pictureTiles", "\(source)", in: library)
    }

    func testCloseGalleryReturnsToTheAlbum() async throws {
        let (_, screen) = try await galleryAlbum()
        try await openGallery(on: screen)
        try await interaction(.closeAlbumGallery, on: screen) {
            try await screen.tap(.button("Close"))
        }
        XCTAssertNil(screen.find(.image("Sleeve scan")))
        XCTAssertNotNil(screen.find(Self.options))
    }

    private func galleryAlbum() async throws -> (FakeLibrary, HostedScreen) {
        try await albumScreen(
            pages: [AlbumPageFixture.page(cover: AlbumGalleryFixture.cover)],
            gallery: AlbumGalleryFixture.answer,
            pictureBytes: AlbumGalleryFixture.bytes(),
            tileLevels: AlbumGalleryFixture.levels
        )
    }

    private func openGallery(on screen: HostedScreen) async throws {
        try await screen.tap(.button(Self.album.title))
        try await screen.untilSettled()
        _ = try await screen.element(.image("Sleeve scan"))
    }

    private func albumScreen(
        pages: [FakeAlbumPage] = [AlbumPageFixture.page()],
        change: FakeAlbumChange? = nil,
        gallery: (@Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery)? = nil,
        pictureBytes: Data? = nil,
        tileLevels: BridgePictureTiles? = nil
    ) async throws -> (FakeLibrary, HostedScreen) {
        let primary = try XCTUnwrap(pages.first)
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [primary.appearance],
                albumPages: pages,
                people: FakePeopleState(persons: [AlbumPageFixture.creditPerson]),
                workPages: [AlbumPageFixture.workPage],
                playAnswer: AlbumPageFixture.playing,
                albumChange: change,
                gallery: gallery,
                pictureBytes: pictureBytes,
                tileLevels: tileLevels
            )
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Lantern Survey, Ternlow Quartet",
            for: self
        )
        try await screen.tap(Self.tile)
        try await screen.untilSettled()
        _ = try await screen.element(Self.options)
        return (library, screen)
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
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == name },
            [RecordedCall(name, arguments)],
            file: file,
            line: line
        )
    }

    private func checkPlay(
        _ action: Interaction,
        control: HostedQuery,
        shuffle: Bool = false,
        fromTrack: Bool = false,
        trackAction: String? = nil
    ) async throws {
        let (library, screen) = try await albumScreen()
        library.handle.fakePlayback.playbackValues.deliver(AlbumPageFixture.playingReturnMarker)
        try await screen.untilSettled("Return Marker in the mini player") {
            screen.find(.button(starting: "Now playing, Return Marker")) != nil
        }
        if shuffle { try await screen.tap(Self.options) }
        try await interaction(action, on: screen) {
            if let trackAction {
                let row = try await screen.element(control)
                try row.activateAction(trackAction)
            }
            else {
                try await screen.tap(control)
            }
        }
        XCTAssertNotNil(
            screen.find(.button(starting: "Now playing, \(AlbumPageFixture.trackTitle)"))
        )
        let track = fromTrack ? AlbumPageFixture.trackId : nil
        assertCall(
            "playRelease",
            "\(Self.album.primaryReleaseId), \(String(describing: track)), \(shuffle)",
            in: library
        )
    }

    private func checkQueue(
        _ action: Interaction,
        item: String,
        call: String,
        trackOnly: Bool = false
    ) async throws {
        let (library, screen) = try await albumScreen()
        if trackOnly {
            try await screen.openMenu(ofRow: Self.track)
        }
        else {
            try await screen.tap(Self.options)
        }
        try await interaction(action, on: screen) {
            try await screen.tap(.button(item))
        }
        let ids =
            trackOnly ? [AlbumPageFixture.trackId] : AlbumPageFixture.page().page.tracks.map(\.id)
        XCTAssertNotNil(screen.find(.any(starting: "Added \(ids.count)")))
        assertCall(call, "\(ids)", in: library)
    }

    private func openRate(on screen: HostedScreen) async throws {
        try await screen.tap(Self.options)
        try await screen.tap(.button("Rate"))
        try await screen.untilSettled()
    }

    private func starRow(_ stars: BridgeStars, on screen: HostedScreen) -> HostedElement? {
        screen.find(.button("\(stars.number) of 5 stars"))
            ?? screen.find(
                .button(
                    String(repeating: "★", count: stars.number)
                        + String(repeating: "☆", count: 5 - stars.number)
                )
            )
    }

    private func checkHeart(adding: Bool, interaction action: Interaction) async throws {
        let (library, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(rating: .heart(hearted: !adding, hearters: nil))],
            change: .rating(.heart(hearted: adding, hearters: nil))
        )
        try await screen.tap(Self.options)
        try await interaction(action, on: screen) {
            try await screen.tap(.button(adding ? "Add heart" : "Remove heart"))
        }
        assertCall("setHearted", "\(Self.ratingTarget), \(adding)", in: library)
        try await screen.tap(Self.options)
        _ = try await screen.element(.button(adding ? "Remove heart" : "Add heart"))
        try await screen.closeMenu()
    }

    private func pinnedAlbum() async throws -> (FakeLibrary, HostedScreen) {
        try await albumScreen(
            pages: [
                AlbumPageFixture.page(
                    storage: AlbumPageFixture.storage(.downloaded, actions: [.unpin], pinned: true)
                )
            ],
            change: .storage(AlbumPageFixture.storage(.available, actions: [.pin]))
        )
    }

    private func multipleReleases() async throws -> (FakeLibrary, HostedScreen) {
        try await albumScreen(
            pages: [
                AlbumPageFixture.page(multipleReleases: true),
                AlbumPageFixture.page(multipleReleases: true, alternate: true),
            ]
        )
    }

    private func showDetails(on screen: HostedScreen) async throws {
        try await screen.scroll(screen.window.bounds.height)
        try await screen.untilSettled()
    }
}
