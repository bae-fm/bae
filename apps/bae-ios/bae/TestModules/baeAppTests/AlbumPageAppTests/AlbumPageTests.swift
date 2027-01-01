import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import baeAppTestSupport
@testable import IosComponents

@MainActor
final class AlbumPageTests: HostedTestCase {
    private static let album = AlbumPageFixture.album
    private static let tile = HostedQuery.button("Lantern Survey, Ternlow Quartet")
    private static let options = HostedQuery.button("Album options")
    private static let track = HostedQuery.button(containing: AlbumPageFixture.trackTitle)
    private static let fourStars = HostedQuery.button("4 of 5 stars")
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
        try await screen.checkWork(.openAlbumOptions) {
            try await screen.tap(Self.options)
        }
        let actions = ["Shuffle", "Play next", "Add to queue", "Rate", "Delete album…"]
        XCTAssertEqual(screen.elements.map(\.label).filter(actions.contains), actions)
        try await screen.closeMenu()
    }

    func testHoldingATrackShowsItsMenu() async throws {
        let (_, screen) = try await albumScreen()
        try await screen.checkWork(.openAlbumTrackMenu) {
            try await screen.openMenu(ofRow: Self.track)
        }
        for title in ["Play next", "Add to queue", "Add to playlist…", "Credits"] {
            XCTAssertNotNil(screen.find(.button(title)), title)
        }
        XCTAssertNotNil(screen.find(.button("Play")))
        XCTAssertNil(screen.find(.button("Go to album")))
        try await screen.tap(.button("Credits"))
    }

    func testTrackCreditsShowsTheTrackAndItsCredits() async throws {
        let (library, screen) = try await albumScreen()
        try await screen.openMenu(ofRow: Self.track)
        try await screen.checkWork(.showAlbumTrackCredits) {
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
        try await screen.checkWork(.closeAlbumTrackCredits) {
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
        try await screen.checkWork(.openAlbumRatingChoices) {
            try await screen.tap(.button("Rate"))
        }
        XCTAssertEqual(screen.find(Self.fourStars)?.isSelected, true)
        XCTAssertNotNil(screen.find(.button("Clear rating")))
        try await screen.closeMenu()
    }

    func testChoosingFourStarsShowsTheRatingOnTheAlbum() async throws {
        let (library, screen) = try await albumScreen(
            change: .rating(.stars(mine: .four, raters: nil))
        )
        try await openRate(on: screen)
        let choice = try XCTUnwrap(screen.find(Self.fourStars))
        try await screen.checkWork(.rateAlbumOnIphone) {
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
        try await screen.checkWork(.clearAlbumRatingOnIphone) {
            try await screen.tap(.button("Clear rating"))
        }
        XCTAssertNil(screen.find(.image("4 of 5 stars")))
        assertCall("setRating", "\(Self.ratingTarget), nil", in: library)
    }

    func testAddHeartDrawsTheHeartOnTheAlbumOnce() async throws {
        try await checkHeart(adding: true, interaction: .heartAlbumOnIphone)
    }

    func testRemoveHeartClearsTheHeartFromTheAlbumOnce() async throws {
        try await checkHeart(adding: false, interaction: .unheartAlbumOnIphone)
    }

    func testReleaseButtonListsBothReleases() async throws {
        let (_, screen) = try await multipleReleases()
        try await screen.checkWork(.openAlbumReleaseChoices) {
            try await screen.tap(.button("Studio pressing"))
        }
        XCTAssertNotNil(screen.find(.button("Field pressing")))
        try await screen.closeMenu()
    }

    func testPickingAnotherReleaseShowsItsTracks() async throws {
        let (library, screen) = try await multipleReleases()
        try await screen.tap(.button("Studio pressing"))
        try await screen.checkWork(.pickAlbumRelease) {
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
        try await screen.checkWork(.albumDelete(.ask)) {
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
        try await screen.checkWork(.albumDelete(.confirm)) {
            try await screen.activate(confirm)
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
        try await screen.checkWork(.albumDelete(.reportFailure)) {
            try await screen.activate(confirm)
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
        try await screen.checkWork(.showAlbumDevice) {
            try await screen.tap(.button("Show where it is"))
        }
        XCTAssertNotNil(screen.find(.text("Not on this device")))
        XCTAssertNotNil(screen.find(.text("Only on Studio Mac")))
        XCTAssertNotNil(screen.find(.button("Done")))
    }

    func testScrollingPastTheTracksShowsTheReleaseDetails() async throws {
        let (library, screen) = try await albumScreen(pages: [AlbumPageFixture.page(extended: true)]
        )
        try await screen.checkWork(.showAlbumReleaseDetails) {
            try await screen.scrollToEnd()
        }
        XCTAssertNotNil(screen.find(.any(starting: "Numbered pressing")))
        XCTAssertNotNil(screen.find(.any(starting: AlbumPageFixture.artistName)))
        assertCall("releaseDetails.setId", Self.album.primaryReleaseId, in: library)
    }

    func testACreditInTheDetailsOpensTheArtistPage() async throws {
        let (library, screen) = try await albumScreen(pages: [AlbumPageFixture.page(extended: true)]
        )
        try await screen.scrollToEnd()
        try await screen.checkWork(.openArtistFromAlbumDetails) {
            try await screen.tap(.any(starting: AlbumPageFixture.artistName))
        }
        XCTAssertNotNil(screen.find(.text(AlbumPageFixture.artistName)))
        assertCall("personHead.setId", AlbumPageFixture.artistId, in: library)
    }

    func testAPartInTheDetailsOpensTheWorkItIsPartOf() async throws {
        let (library, screen) = try await albumScreen(pages: [AlbumPageFixture.page(extended: true)]
        )
        try await screen.scrollToEnd()
        try await screen.checkWork(.openWorkFromAlbumDetails) {
            try await screen.tap(.any(starting: "Outward Traverse"))
        }
        XCTAssertNotNil(screen.find(.any(starting: AlbumPageFixture.work.title)))
        XCTAssertNotNil(screen.find(.button(starting: AlbumPageFixture.part.title)))
        assertCall("workHead.setId", AlbumPageFixture.work.workId, in: library)
    }
}

extension AlbumPageTests {
    @objc
    func testCancelPinReturnsThePinActionToTheMenu() async throws {
        let (library, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(storage: AlbumPageFixture.storage(.queued))],
            change: .storage(AlbumPageFixture.storage(.available, actions: [.pin]))
        )
        try await screen.checkWork(.albumPin(.cancel)) {
            try await screen.tap(.button("Cancel"))
        }
        XCTAssertNil(screen.find(.text("Queued to pin")))
        assertCall("cancelDownload", Self.album.primaryReleaseId, in: library)
        try await screen.tap(Self.options)
        _ = try await screen.element(.button("Pin"))
        try await screen.closeMenu()
    }

    /// A library that a computer keeps, which no cloud has.
    private static let keptOnAComputer = BridgeRecordedStorage(
        location: .ownComputer(computer: "Studio Mac"),
        access: nil
    )

    @objc
    func testUnpinSaysThatTheReleaseStaysOnTheComputerThatKeepsTheLibrary() async throws {
        let (_, screen) = try await albumScreen(
            pages: [
                AlbumPageFixture.page(
                    storage: AlbumPageFixture.storage(.downloaded, actions: [.unpin])
                )
            ],
            keptIn: Self.keptOnAComputer
        )
        try await screen.tap(Self.options)
        try await screen.settledTap(.button("Unpin"))
        _ = try await screen.element(
            .any(
                containing:
                    "The release stays on Studio Mac and plays from there while it answers."
            )
        )
    }

    @objc
    func testDeletingAnAlbumOfALibraryThatAComputerKeepsNamesNoCloud() async throws {
        let error = BridgeError.Diagnostic(
            category: .database,
            detail: "The album cannot be deleted."
        )
        let (_, screen) = try await albumScreen(
            change: .refuseDelete(error),
            keptIn: Self.keptOnAComputer
        )
        try await screen.tap(Self.options)
        try await screen.settledTap(.button("Delete album…"))
        _ = try await screen.element(
            .any(
                containing:
                    "bae will permanently delete every release of this album from your devices, and keep"
            )
        )
        try await screen.settledTap(.button("Delete"))
        let notice = try await screen.element(
            .any(containing: "Its releases are still on your devices.")
        )
        XCTAssertFalse(notice.label.contains("cloud"), notice.label)
    }

    @objc
    func testRetryPinReplacesTheFailureWithTheQueuedStatus() async throws {
        let (library, screen) = try await albumScreen(
            pages: [
                AlbumPageFixture.page(
                    storage: AlbumPageFixture.storage(
                        .failed(
                            error: .Diagnostic(category: .network, detail: "The download failed.")
                        )
                    )
                )
            ],
            change: .storage(AlbumPageFixture.storage(.queued))
        )
        try await screen.checkWork(.albumPin(.retry)) {
            try await screen.tap(.button("Retry"))
        }
        XCTAssertNil(screen.find(.text("Could not pin")))
        XCTAssertNotNil(screen.find(.text("Queued to pin")))
        assertCall("retryDownload", Self.album.primaryReleaseId, in: library)
    }

    @objc
    func testRetryOnAWaitingPinShowsTheQueuedStatus() async throws {
        let original = BridgeAwaitedOriginal(
            fileName: "01 Harbor Lights.flac",
            problem: .missing,
            computer: "Studio Mac"
        )
        let (library, screen) = try await albumScreen(
            pages: [
                AlbumPageFixture.page(
                    storage: AlbumPageFixture.storage(.waiting(original: original))
                )
            ],
            change: .storage(AlbumPageFixture.storage(.queued))
        )
        for shown in ["Waiting to pin", "01 Harbor Lights.flac is missing on Studio Mac."] {
            XCTAssertNotNil(screen.find(.any(containing: shown)), shown)
        }
        try await screen.checkWork(.albumPin(.retry)) {
            try await screen.tap(.button("Retry"))
        }
        XCTAssertNil(screen.find(.any(containing: "Waiting to pin")))
        XCTAssertNotNil(screen.find(.text("Queued to pin")))
        assertCall("retryDownload", Self.album.primaryReleaseId, in: library)
    }
}

extension AlbumPageTests {
    @objc
    func testAWorkInTheDetailsThatTheLibraryLacksOpensItsPage() async throws {
        let fixture = AlbumPageFixture.page(extended: true)
        var details = try XCTUnwrap(fixture.details)
        details.creditSections = [
            .works(
                heading: .works,
                works: [
                    BridgeDetailsWork(
                        workId: "harbor-study",
                        title: "Harbor Study",
                        depth: 0,
                        page: .lacked(workKey: "harbor-study"),
                        composers: nil,
                        tracks: nil
                    )
                ]
            )
        ]
        let (library, screen) = try await albumScreen(pages: [
            FakeAlbumPage(
                page: fixture.page,
                storage: fixture.storage,
                details: details,
                credits: fixture.credits
            )
        ])
        try await screen.scrollToEnd()
        try await screen.checkWork(.lackedPage(.openLackedWorkFromHeldAlbum)) {
            try await screen.tap(.any(starting: "Harbor Study"))
        }
        assertCall("lackedWork.setId", "harbor-study", in: library)
    }

    @objc
    func testTheDiscogsNoticeInTheDetailsOpensItsPage() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var opened: [URL] = []
        let (_, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(extended: true, discogsPage: page)],
            openURL: { opened.append($0) }
        )
        try await screen.scrollToEnd()
        try await screen.checkWork(.openDiscogsPageFromAlbumDetails) {
            try await screen.tap(.any(starting: "Data provided by Discogs."))
        }
        XCTAssertEqual(opened, [page])
    }

    @objc
    func testATapOnACatalogLinkInTheDetailsOpensItsPage() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/musicbrainz"))
        var opened: [URL] = []
        let (_, screen) = try await albumScreen(
            pages: [
                AlbumPageFixture.page(
                    extended: true,
                    catalogs: [BridgeReleaseRecord(catalog: .musicBrainz, url: page)]
                )
            ],
            openURL: { opened.append($0) }
        )
        try await screen.scrollToEnd()
        try await screen.checkWork(.openCatalogPageFromAlbumDetails) {
            try await screen.tap(.any(starting: "MusicBrainz"))
        }
        XCTAssertEqual(opened, [page])
    }

    @objc
    func testADeleteThatEndsUnderTheArtistPageClosesBothPages() async throws {
        let (library, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(extended: true)],
            change: .delete
        )
        try await screen.scrollToEnd()
        // The release's details, with the artist's credit, are read as the
        // scroll reaches them.
        try await screen.untilSettled()
        try await screen.tap(Self.options)
        try await screen.tap(.button("Delete album…"))
        library.line.hold(call: "deleteAlbum")
        try await screen.tap(.button("Delete"))
        try await screen.untilSettled("the delete to be asked for") {
            library.line.calls.all.contains { $0.name == "deleteAlbum" }
        }
        try await screen.tap(.any(starting: AlbumPageFixture.artistName))
        try await screen.untilSettled("the artist page to open over the album") {
            library.line.calls.all.contains {
                $0 == RecordedCall("personHead.setId", AlbumPageFixture.artistId)
            }
        }
        let over = try await screen.performing(
            .albumDelete(.finishUnderArtistPage),
            settling: "the album page to close with the artist page over it"
        ) {
            XCTAssertTrue(library.line.handOnHeld(call: "deleteAlbum"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(screen.find(.text("No albums yet")))
        XCTAssertNil(screen.find(.text(AlbumPageFixture.artistName)))
    }

    @objc
    func testTrackAddToPlaylistOpensThePlaylistSheet() async throws {
        let (library, screen) = try await albumScreen()
        try await screen.openMenu(ofRow: Self.track)
        let before = library.line.calls.all.count
        try await screen.checkWork(.showAlbumTrackPlaylists) {
            try await screen.tap(.button("Add to playlist…"))
        }
        XCTAssertNotNil(screen.find(.text("Add to playlist")))
        XCTAssertNotNil(screen.find(.button(starting: "New playlist")))
        XCTAssertTrue(
            library.line.calls.all.dropFirst(before)
                .contains(RecordedCall("subscribePlaylistAddTargets"))
        )
    }

    @objc
    func testTheCoverOpensTheGalleryOnTheSleeve() async throws {
        let (library, screen) = try await galleryAlbum()
        try await screen.checkWork(.openAlbumGallery) {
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

    @objc
    func testAGalleryThumbnailShowsTheOtherPicture() async throws {
        let (library, screen) = try await galleryAlbum()
        try await openGallery(on: screen)
        try await screen.checkWork(.pickAlbumPicture) {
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

    @objc
    func testTheStripKeepsTheShownThumbnailCenteredAsAnEarlierOneWidens() async throws {
        // The gallery opens on its second picture.
        let (library, screen) = try await galleryAlbum(
            gallery: {
                AlbumGalleryFixture.answer($0)
                    .shown(focus: $0.focus ?? AlbumGalleryFixture.insert.key)
            },
            pictureBytes: AlbumGalleryFixture.wideBytes
        )
        let read = "fetchReleaseImageBytes"
        library.line.hold(call: read)
        try await screen.tap(.button(Self.album.title))
        try await screen.untilSettled()
        try assertCentredInStrip("Insert scan", on: screen)
        let narrow = try XCTUnwrap(screen.find(.button("Sleeve scan"))).frame.width
        // The line answers these reads in the order of their arguments, the
        // shown insert's before the sleeve's, so the earlier thumbnail widens
        // last.
        try await screen.checkWork(.galleryStrip(.widenedThumbnail)) {
            library.line.release(call: read)
        }
        let wide = try XCTUnwrap(screen.find(.button("Sleeve scan"))).frame.width
        XCTAssertGreaterThan(wide, narrow)
        try assertCentredInStrip("Insert scan", on: screen)
    }

    @objc
    func testANewStripWidthPutsTheShownThumbnailBack() async throws {
        let (_, screen) = try await galleryAlbum()
        try await openGallery(on: screen)
        let thumbnail = try await screen.element(.button("Sleeve scan"))
        let strip = try XCTUnwrap(screen.view(of: UIScrollView.self, at: thumbnail.frame))
        // The person drags the strip.
        strip.setContentOffset(
            CGPoint(x: strip.contentOffset.x + 50, y: strip.contentOffset.y),
            animated: false
        )
        try await screen.untilSettled()
        try await screen.checkWork(.galleryStrip(.newWidth)) {
            screen.window.frame.size.width -= 60
            screen.window.layoutIfNeeded()
        }
        try assertCentredInStrip("Sleeve scan", on: screen)
    }

    @objc
    func testZoomingAGalleryPictureRequestsItsTiles() async throws {
        let (library, screen) = try await galleryAlbum()
        try await openGallery(on: screen)
        let picture = try XCTUnwrap(
            screen.views(of: IosZoomScrollView.self)
                .first {
                    $0.picture.accessibilityLabel == "Sleeve scan"
                }
        )
        let callsBeforeZoom = library.line.calls.all.count
        try await screen.checkWork(.zoomAlbumPicture) {
            picture.setZoomScale(2, animated: false)
        }
        XCTAssertGreaterThan(picture.zoomScale, picture.minimumZoomScale)
        let source = AlbumGalleryFixture.sleeve.image
        let zoomCalls = library.line.calls.all.dropFirst(callsBeforeZoom)
        XCTAssertTrue(zoomCalls.contains(RecordedCall("pictureTiles", "\(source)")))
        let tiles = zoomCalls.filter {
            $0.name == "pictureTile" && $0.arguments.hasPrefix("\(source), ")
        }
        XCTAssertFalse(tiles.isEmpty, "Zoom did not fetch visible tiles for \(source).")
    }

    @objc
    func testTheLightboxRingFollowsThePicturesReadAndRetryStartsWithNone() async throws {
        let (library, screen) = try await galleryAlbum()
        let read = "fetchReleaseImageBytes"
        let source = AlbumGalleryFixture.sleeve.image
        library.line.hold(call: read)
        library.handle.seedReleaseImageFailure(
            BridgeError.Diagnostic(category: .databaseBusy, detail: "busy")
        )
        try await screen.tap(.button(Self.album.title))
        try await screen.untilSettled()

        // How much of its circle the ring of the shown page fills, the
        // turning arc's quarter while it has no share.
        func filled() -> CGFloat? {
            let ring = screen.views(of: IosProgressRingView.self)
                .first {
                    let frame = $0.convert($0.bounds, to: nil)
                    return screen.window.bounds.contains(CGPoint(x: frame.midX, y: frame.midY))
                }
            return ring?.layer.sublayers?.compactMap { $0 as? CAShapeLayer }.last?.strokeEnd
        }
        func deliver(_ share: Double) async throws {
            let stream = try XCTUnwrap(library.handle.pictureReadShares.value[source])
            stream.deliver([ShareChange(key: Data(), value: share)])
            try await screen.untilSettled("the ring to show the share") { filled() == share }
        }
        func answerReads() async throws {
            while library.line.handOnHeld(call: read) {
                try await screen.untilSettled()
            }
        }

        XCTAssertEqual(filled(), 0.25)
        try await deliver(0.4)
        try await answerReads()
        XCTAssertNotNil(screen.find(.button("Retry")))

        library.handle.seedReleaseImageFailure(nil)
        try await screen.tap(.button("Retry"))
        try await screen.untilSettled()
        XCTAssertEqual(filled(), 0.25)
        try await deliver(0.6)
        try await answerReads()
        XCTAssertNotNil(screen.find(.image("Sleeve scan")))
        XCTAssertNil(filled())

        // Each load of the picture followed its read.
        let followed = library.line.calls.all.filter {
            $0.name == "feedPictureReadShare" && $0.arguments.hasPrefix("\(source), ")
        }
        XCTAssertEqual(followed.count, 2)
        XCTAssertEqual(followed.first, followed.last)
    }

    @objc
    func testATapOnTheGalleryDiscogsNoticeOpensItsPage() async throws {
        let page = try XCTUnwrap(URL(string: "https://example.com/discogs"))
        var opened: [URL] = []
        let (_, screen) = try await galleryAlbum(
            gallery: AlbumGalleryFixture.discogsAnswer(page: page),
            openURL: { opened.append($0) }
        )
        try await openGallery(on: screen)
        try await screen.checkWork(.openDiscogsPageFromAlbumGallery) {
            try await screen.tap(.any(starting: "Data provided by Discogs."))
        }
        XCTAssertEqual(opened, [page])
        XCTAssertNotNil(screen.find(.image("Sleeve scan")), "the gallery stays open")
    }

    @objc
    func testCloseGalleryReturnsToTheAlbum() async throws {
        let (_, screen) = try await galleryAlbum()
        try await openGallery(on: screen)
        try await screen.checkWork(.closeAlbumGallery) {
            try await screen.tap(.button("Close"))
        }
        XCTAssertNil(screen.find(.image("Sleeve scan")))
        XCTAssertNotNil(screen.find(Self.options))
    }

    private func galleryAlbum(
        gallery: @escaping @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery =
            AlbumGalleryFixture.answer,
        pictureBytes: Data = AlbumGalleryFixture.bytes,
        openURL: (@MainActor (URL) -> Void)? = nil
    ) async throws -> (FakeLibrary, HostedScreen) {
        try await albumScreen(
            pages: [AlbumPageFixture.page(cover: AlbumGalleryFixture.cover)],
            gallery: gallery,
            pictureBytes: pictureBytes,
            tileLevels: AlbumGalleryFixture.levels,
            openURL: openURL
        )
    }

    private func assertCentredInStrip(
        _ name: String,
        on screen: HostedScreen,
        file: StaticString = #filePath,
        line: UInt = #line
    ) throws {
        let thumbnail = try XCTUnwrap(screen.find(.button(name)), file: file, line: line).frame
        let strip = try XCTUnwrap(
            screen.view(of: UIScrollView.self, at: thumbnail),
            file: file,
            line: line
        )
        let middle = strip.convert(strip.bounds, to: nil).midX
        XCTAssertEqual(thumbnail.midX, middle, accuracy: 1, file: file, line: line)
    }

    private func openGallery(on screen: HostedScreen) async throws {
        try await screen.tap(.button(Self.album.title))
        try await screen.untilSettled()
        _ = try await screen.element(.image("Sleeve scan"))
    }
}

extension AlbumPageTests {
    private func albumScreen(
        pages: [FakeAlbumPage] = [AlbumPageFixture.page()],
        change: FakeAlbumChange? = nil,
        keptIn storage: BridgeRecordedStorage? = nil,
        gallery: (@Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery)? = nil,
        pictureBytes: Data? = nil,
        tileLevels: BridgePictureTiles? = nil,
        openURL: (@MainActor (URL) -> Void)? = nil
    ) async throws -> (FakeLibrary, HostedScreen) {
        let primary = try XCTUnwrap(pages.first)
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [primary.appearance],
                albumPages: pages,
                people: FakePeopleState(
                    persons: [AlbumPageFixture.creditPerson],
                    works: [AlbumPageFixture.workPage]
                ),
                playAnswer: AlbumPageFixture.playing,
                coverBytes: pictureBytes,
                albumChange: change,
                gallery: gallery,
                pictureBytes: pictureBytes,
                tileLevels: tileLevels
            ),
            recordedStorage: storage
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Lantern Survey, Ternlow Quartet",
            openURL: openURL,
            for: self
        )
        try await screen.tap(Self.tile)
        try await screen.untilSettled()
        _ = try await screen.element(Self.options)
        return (library, screen)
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

    private func openRate(on screen: HostedScreen) async throws {
        try await screen.tap(Self.options)
        try await screen.tap(.button("Rate"))
        try await screen.untilSettled()
    }

    private func checkHeart(adding: Bool, interaction action: Interaction) async throws {
        let (library, screen) = try await albumScreen(
            pages: [AlbumPageFixture.page(rating: .heart(hearted: !adding, hearters: nil))],
            change: .rating(.heart(hearted: adding, hearters: nil))
        )
        try await screen.tap(Self.options)
        var drawn: [Bool] = []
        try await screen.checkWork(action) {
            try await screen.tap(.button(adding ? "Add heart" : "Remove heart"))
            drawn = try await screen.drawnAtEachStep(after: "setHearted") {
                screen.find(.image("Hearted")) != nil
            }
        }
        XCTAssertTrue(drawn.allSatisfy { $0 == adding }, "\(drawn)")
        assertCall("setHearted", "\(Self.ratingTarget), \(adding)", in: library)
        try await screen.tap(Self.options)
        _ = try await screen.element(.button(adding ? "Remove heart" : "Add heart"))
        try await screen.closeMenu()
    }

    private func multipleReleases() async throws -> (FakeLibrary, HostedScreen) {
        try await albumScreen(
            pages: [
                AlbumPageFixture.page(multipleReleases: true),
                AlbumPageFixture.page(multipleReleases: true, alternate: true),
            ]
        )
    }
}

extension AlbumPageTests {
    @objc
    func testAnAlbumDeletedOnAnotherDeviceSaysItLeftTheLibrary() async throws {
        let (library, screen) = try await albumScreen(change: .delete)
        let albums = try XCTUnwrap(library.handle.albumArea)
        let gone = HostedQuery.text("This album is not in your library anymore.")
        let over = try await screen.performing(
            .leftLibrary(.openAlbum),
            settling: "the album page to say that the album left the library",
            until: { screen.find(gone) != nil }
        ) {
            albums.removeFromLibrary(Self.album.id)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(screen.find(Self.options))
        XCTAssertNotNil(screen.find(.button("Albums")))
        XCTAssertFalse(library.line.calls.all.contains { $0.name == "deleteAlbum" })
    }
}

extension AlbumPageTests {
    @objc
    func testAReadThatAnswersAfterItFailedShowsThePageAgain() async throws {
        let (library, screen) = try await albumScreen()
        let albums = try XCTUnwrap(library.handle.albumArea)
        let failed = HostedQuery.text("Could not load this album")
        albums.releaseFailure.change {
            $0 = BridgeError.Diagnostic(category: .network, detail: "offline")
        }
        albums.releaseChanged(albumId: Self.album.id)
        try await screen.untilSettled("the page to show the failure") { screen.find(failed) != nil }
        XCTAssertNotNil(screen.find(.button("Retry")))
        XCTAssertNil(screen.find(Self.track))

        albums.releaseFailure.change { $0 = nil }
        let over = try await screen.performing(
            .albumPageReadAgain,
            settling: "the album page to show again",
            until: { screen.find(Self.track) != nil }
        ) {
            albums.releaseChanged(albumId: Self.album.id)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNil(screen.find(failed))
    }
}

extension AlbumPageTests {
    @objc
    func testPlayShowsTheFirstTrackInTheMiniPlayer() async throws {
        try await checkPlay(.playAlbum, control: .button("Play"))
    }

    @objc
    func testShuffleShowsThePlayingTrackInTheMiniPlayer() async throws {
        try await checkPlay(.shuffleAlbum, control: .button("Shuffle"), shuffle: true)
    }

    @objc
    func testTappingATrackShowsItInTheMiniPlayer() async throws {
        try await checkPlay(.playAlbumTrack, control: Self.track, fromTrack: true)
    }

    @objc
    func testTheTrackPlayActionShowsThePlayingTrack() async throws {
        try await checkPlay(
            .playTrackFromAlbumMenu,
            control: Self.track,
            fromTrack: true,
            trackAction: "Play"
        )
    }

    @objc
    func testAlbumPlayNextShowsHowManyTracksItAdded() async throws {
        try await checkQueue(.playAlbumNext, item: "Play next", call: "addNext")
    }

    @objc
    func testAlbumAddToQueueShowsHowManyTracksItAdded() async throws {
        try await checkQueue(.addAlbumToQueue, item: "Add to queue", call: "addToQueue")
    }

    @objc
    func testTrackPlayNextShowsThatItAddedOneTrack() async throws {
        try await checkQueue(
            .playAlbumTrackNext,
            item: "Play next",
            call: "addNext",
            trackOnly: true
        )
    }

    @objc
    func testTrackAddToQueueShowsThatItAddedOneTrack() async throws {
        try await checkQueue(
            .addAlbumTrackToQueue,
            item: "Add to queue",
            call: "addToQueue",
            trackOnly: true
        )
    }

    /// The album's read marks the row of the track that plays, and a tap on
    /// that row pauses it, after which the read marks the row as paused.
    @objc
    func testATapPlaysTheTrackAndATapOnItsMarkedRowPausesIt() async throws {
        let (library, screen) = try await albumScreen()
        let title = AlbumPageFixture.trackTitle
        let playingRow = HostedQuery.button(starting: "Now playing, \(title),")
        try await screen.tap(Self.track)
        try await screen.untilSettled("the row marks its track as playing") {
            screen.find(playingRow) != nil
        }
        try await screen.tap(playingRow)
        XCTAssertEqual(library.line.calls.all.filter { $0.name == "pause" }.count, 1)
        library.handle.deliverPlayback(AlbumPageFixture.paused)
        try await screen.untilSettled("the row marks its track as paused") {
            screen.find(.button(starting: "Paused, \(title),")) != nil
        }
    }

    private func checkPlay(
        _ action: Interaction,
        control: HostedQuery,
        shuffle: Bool = false,
        fromTrack: Bool = false,
        trackAction: String? = nil
    ) async throws {
        let (library, screen) = try await albumScreen()
        library.handle.deliverPlayback(AlbumPageFixture.playingReturnMarker)
        try await screen.untilSettled("Return Marker in the mini player") {
            screen.find(.button(starting: "Now playing, Return Marker")) != nil
        }
        if shuffle { try await screen.tap(Self.options) }
        try await screen.checkWork(action) {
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
        try await screen.checkWork(action) {
            try await screen.tap(.button(item))
        }
        let ids =
            trackOnly ? [AlbumPageFixture.trackId] : AlbumPageFixture.page().page.tracks.map(\.id)
        XCTAssertNotNil(screen.find(.any(starting: "Added \(ids.count)")))
        assertCall(call, "\(ids)", in: library)
    }
}
