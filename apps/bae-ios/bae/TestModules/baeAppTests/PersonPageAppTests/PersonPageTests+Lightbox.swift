import BaeKit
import FakeCore
import UIKit
import XCTest

@testable import IosComponents
@testable import baeAppTestSupport

/// Spec, §3.7: a person's pictures over their page.
extension PersonPageTests {
    private static let photo = HostedQuery.button(Fixture.artist)
    private static let kept = "Kept in your library"
    private static let commons = "From Wikimedia Commons"

    @objc
    func testThePhotoOpensTheMainPictureAndTheStripShowsEachOther() async throws {
        let (library, screen) = try await artistPage(
            page: Self.picturedArtist,
            pictureBytes: AlbumGalleryFixture.bytes
        )
        try await screen.checkWork(.personLightbox(.open), activating: Self.photo)
        assertCall("subscribePersonGallery", Fixture.artistId, in: library)
        XCTAssertNotNil(screen.find(.text(Self.kept)))
        // Two kept pictures, then Wikimedia Commons', and Discogs still asked.
        XCTAssertEqual(Self.shownThumbnails(on: screen), [true, false, false])
        XCTAssertNotNil(screen.find(.any(starting: "Discogs")))

        let second = try XCTUnwrap(Self.thumbnails(on: screen).dropFirst().first)
        try await screen.checkWork(.personLightbox(.pickThumbnail)) {
            try await screen.activate(second)
        }
        XCTAssertEqual(Self.shownThumbnails(on: screen), [false, true, false])
        XCTAssertNotNil(screen.find(.text(Self.kept)))

        try await screen.tap(.button(Self.commons))
        try await screen.untilSettled("Wikimedia Commons' picture") {
            screen.find(.text(Self.commons)) != nil
        }
        XCTAssertEqual(Self.shownThumbnails(on: screen), [false, false, true])
    }

    @objc
    func testClosingTheLightboxEndsItsReadWhileASourceIsAsked() async throws {
        let (library, screen) = try await artistPage(page: Self.linkedArtist(.waiting))
        try await screen.tap(Self.photo)
        try await screen.untilSettled("the lightbox to open") {
            screen.find(.button("Close")) != nil
        }
        let people = library.handle.fakePeople
        XCTAssertEqual(people.endedGalleries(of: Fixture.artistId), 0)

        try await screen.checkWork(.personLightbox(.close), activating: .button("Close"))
        XCTAssertNil(screen.find(.button("Close")))
        XCTAssertEqual(people.endedGalleries(of: Fixture.artistId), 1)
    }

    @objc
    func testAPersonWithNoPhotoOpensTheirRecordsPictures() async throws {
        let (library, screen) = try await artistPage(page: Self.linkedArtist(.waiting))
        try await screen.tap(Self.photo)
        try await screen.untilSettled("the lightbox to open") {
            screen.find(.button("Close")) != nil
        }
        assertCall("subscribePersonGallery", Fixture.artistId, in: library)
        XCTAssertNil(screen.find(.any(starting: "No pictures of")))

        let people = library.handle.fakePeople
        people.publishGallery(Self.oneCommonsPicture, for: Fixture.artistId)
        try await screen.untilSettled("Wikimedia Commons' picture") {
            screen.find(.text(Self.commons)) != nil
        }

        people.publishGallery(.noPictures, for: Fixture.artistId)
        try await screen.untilSettled("the words for no picture") {
            screen.find(.any(starting: "No pictures of \(Fixture.artist)")) != nil
        }
        try await screen.tap(.button("Done"))
        try await screen.untilSettled("the lightbox to close and end its read") {
            screen.find(.button("Close")) == nil
                && people.endedGalleries(of: Fixture.artistId) == 1
        }
    }

    @objc
    func testAPersonWithNoRecordAndNoPhotoHasNoButton() async throws {
        let (_, screen) = try await artistPage()
        XCTAssertNotNil(screen.find(.text(Fixture.artist)))
        XCTAssertNil(screen.find(Self.photo))
    }

    @objc
    func testAPersonsPictureDoesNotZoom() async throws {
        let (_, screen) = try await artistPage(page: Self.linkedArtist(Self.oneCommonsPicture))
        try await screen.tap(Self.photo)
        try await screen.untilSettled("the picture to be drawn") {
            !screen.views(of: IosZoomScrollView.self).isEmpty
        }
        let page = try XCTUnwrap(screen.views(of: IosZoomScrollView.self).first)
        let before = page.picture.convert(page.picture.bounds, to: nil)
        page.setZoomScale(2, animated: false)
        try await screen.untilSettled()
        XCTAssertEqual(page.picture.convert(page.picture.bounds, to: nil), before)
    }

    @objc
    func testTheLightboxNamesTheSourceItCannotReach() async throws {
        let (_, screen) = try await artistPage(
            page: Self.linkedArtist(.unreachable(sources: [.commons]))
        )
        try await screen.tap(Self.photo)
        try await screen.untilSettled("the source bae cannot reach") {
            screen.find(.any(starting: "bae cannot reach Wikimedia Commons.")) != nil
        }
    }

    /// The artist, who links a record and has no photo, whose lightbox shows
    /// `gallery`.
    private static func linkedArtist(_ gallery: BridgePersonGallery) -> FakePerson {
        var person = Fixture.artistPage
        person.head.linked = [Fixture.catalogRecord]
        person.gallery = gallery
        return person
    }

    /// The artist with a photo, two kept pictures and one from Wikimedia
    /// Commons, while Discogs is still asked.
    private static var picturedArtist: FakePerson {
        let kept = ["main", "second"]
            .map { id in
                picture(
                    id,
                    .kept(image: BridgeImageRef(id: id, version: "1", imageType: .personPicture))
                )
            }
        var person = linkedArtist(
            .pictures(
                groups: [
                    .library(pictures: kept),
                    .source(source: .commons, pictures: [commonsPicture]),
                    .waiting(source: .discogs),
                ],
                opensOn: kept[0],
                showsStrip: true,
                keepsDiscogsLine: false
            )
        )
        person.head.picture = BridgeImageRef(id: "main", version: "1", imageType: .personPicture)
        return person
    }

    private static let commonsPicture = picture(
        Fixture.sourceAddress,
        .source(source: .commons, url: Fixture.sourceAddress)
    )

    private static let oneCommonsPicture = BridgePersonGallery.pictures(
        groups: [.source(source: .commons, pictures: [commonsPicture])],
        opensOn: commonsPicture,
        showsStrip: false,
        keepsDiscogsLine: false
    )

    private static func picture(_ id: String, _ image: BridgePersonGalleryImage)
        -> BridgePersonGalleryPicture
    {
        BridgePersonGalleryPicture(id: id, image: image, discogsPage: nil, neighbours: nil)
    }

    /// The strip's thumbnails, in its order.
    private static func thumbnails(on screen: HostedScreen) -> [HostedElement] {
        screen.elements.filter {
            HostedQuery.button(kept).matches($0) || HostedQuery.button(commons).matches($0)
        }
    }

    /// Whether each thumbnail of the strip is the shown picture's.
    private static func shownThumbnails(on screen: HostedScreen) -> [Bool] {
        thumbnails(on: screen).map(\.isSelected)
    }
}
