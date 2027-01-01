import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A person's pictures over their page: what opens them, the order the arrow
/// keys go through them in, and what the lightbox says without a picture.
@MainActor
@Suite("A person's lightbox")
struct PersonLightboxTests {
    private static let personId = "person-artist"
    private static let keptCaption = "Kept in your library"
    private static let commonsCaption = "From Wikimedia Commons"

    @Test(
        "A click on the photo opens the main picture, and the arrow keys go on to each source's"
    )
    func thePhotoOpensThePicturesAndTheArrowsGoOnToEachSources() async throws {
        let gallery = Self.pictures([
            Self.kept(["main", "second"]),
            Self.commons,
        ])
        try await Self.open(photo: true, gallery: gallery) { run in
            try await run.withKeyFocus {
                let opened = try await run.overBudget(
                    .personPage(.openPictures),
                    settling: "the main picture to open",
                    until: { run.popover != nil }
                ) {
                    try run.pressPhoto()
                }
                try await run.openPopover()
                #expect(try run.captionReads(Self.keptCaption))
                #expect(run.calls("subscribePersonGallery") == [Self.personId])
                #expect(run.shownPicture == "main")

                let moved = try await run.overBudget(
                    .personPage(.showNextPicture),
                    settling: "the second kept picture",
                    focusing: run.lightboxPanel,
                    until: { run.shownPicture == "second" }
                ) {
                    try HostedInput.keyDown(.rightArrow, in: run.lightboxPanel)
                }
                #expect(opened.isEmpty, "\(opened.joined(separator: "\n"))")
                #expect(moved.isEmpty, "\(moved.joined(separator: "\n"))")

                try HostedInput.keyDown(.rightArrow, in: run.lightboxPanel)
                try await run.settled("the source's picture") {
                    run.shownPicture == "commons"
                }
                #expect(try run.captionReads(Self.commonsCaption))
                #expect(try !run.captionReads(Self.keptCaption))
            }
        }
    }

    @Test(
        "Without a photo, a linked record's pictures open, else words say none"
    )
    func withoutAPhotoARecordsPicturesOpenElseWordsSayNone() async throws {
        try await Self.open(photo: false, gallery: .waiting) { run in
            try await run.withKeyFocus {
                try run.pressPhoto()
                _ = try await run.layerControl(
                    named: "Close",
                    "the lightbox to open"
                )
                #expect(try !run.lightboxSays("No pictures of"))

                run.handle.fakePeople.publishGallery(
                    Self.pictures([
                        Self.commons
                    ]),
                    for: Self.personId
                )
                try await run.settled("the source's picture") {
                    try run.lightboxSays(Self.commonsCaption)
                }

                run.handle.fakePeople.publishGallery(
                    .noPictures,
                    for: Self.personId
                )
                try await run.settled("the words for no picture") {
                    try run.lightboxSays("No pictures of Artist")
                }
                try run.press(
                    try await run.layerControl(
                        named: "Done",
                        "the lightbox to offer Done"
                    )
                )
                try await run.settled("the lightbox to close") {
                    run.target.uiStore.lightbox == nil
                }
            }
        }
    }

    @Test("A person with no photo and no linked record has no button")
    func aPersonWithNoPhotoAndNoRecordHasNoButton() async throws {
        try await Self.open(photo: false, linked: false, gallery: .noPictures) {
            run in
            let button = try run.element(named: "Artist", as: .button)
            #expect(button == nil)
        }
    }

    @Test(
        "With no picture, the lightbox names the sources bae cannot reach, then the key Discogs needs"
    )
    func withNoPictureTheLightboxSaysWhy() async throws {
        try await Self.open(
            photo: false,
            gallery: .unreachable(sources: [.commons, .discogs])
        ) { run in
            try await run.withKeyFocus {
                try await run.openLightbox(
                    showing: "bae cannot reach Wikimedia Commons or Discogs."
                )
                run.handle.fakePeople.publishGallery(
                    .discogsNeedsKey,
                    for: Self.personId
                )
                try await run.settled("the words for a missing key") {
                    try run.lightboxSays("Needs a key")
                }
            }
        }
    }

    @Test("A source that has not answered keeps its name beside the pictures")
    func aWaitingSourceKeepsItsNameUntilItsCallFails() async throws {
        let waiting = BridgePersonGalleryGroup.waiting(source: .commons)
        let kept = Self.kept(["main", "second"])
        try await Self.open(
            photo: true,
            gallery: Self.pictures([kept, waiting])
        ) { run in
            try await run.withKeyFocus {
                try await run.openLightbox(showing: Self.keptCaption)
                #expect(try run.lightboxSays("Wikimedia Commons"))

                // The call failed: the group goes, and nothing says so.
                run.handle.fakePeople.publishGallery(
                    Self.pictures([kept]),
                    for: Self.personId
                )
                try await run.settled("the source to leave the strip") {
                    try !run.lightboxSays("Wikimedia Commons")
                }
                #expect(run.shownPicture == "main")
                #expect(try !run.lightboxSays("bae cannot reach"))
            }
        }
    }

    @Test("A double-click on a person's picture leaves its size")
    func aDoubleClickLeavesAPicturesSize() async throws {
        let gallery = Self.pictures([
            Self.commons
        ])
        try await Self.open(photo: false, gallery: gallery) { run in
            try await run.withKeyFocus {
                try await run.openLightbox(showing: Self.commonsCaption)
                try await run.settled("the picture to be drawn") {
                    run.zoomIfShown != nil
                }
                let zoom = try #require(run.zoomIfShown)
                let before = zoom.picture.convert(zoom.picture.bounds, to: nil)

                try HostedInput.doubleClick(
                    at: CGPoint(x: before.midX, y: before.midY),
                    in: run.lightboxPanel
                )
                try await run.settled()

                #expect(!zoom.isZoomed)
                #expect(
                    zoom.picture.convert(zoom.picture.bounds, to: nil)
                        == before
                )
                #expect(run.target.uiStore.lightbox != nil)
            }
        }
    }

    @Test("Closing the lightbox ends its read while a source is asked")
    func closingTheLightboxEndsItsRead() async throws {
        try await Self.open(photo: false, gallery: .waiting) { run in
            try await run.withKeyFocus {
                try run.pressPhoto()
                _ = try await run.layerControl(
                    named: "Close",
                    "the lightbox to open"
                )
                let people = run.handle.fakePeople
                #expect(people.endedGalleries(of: Self.personId) == 0)

                let closed = try await run.overBudget(
                    .personPage(.closePictures),
                    settling: "the read to end",
                    focusing: run.lightboxPanel,
                    until: { people.endedGalleries(of: Self.personId) == 1 }
                ) {
                    try HostedInput.keyDown(.escape, in: run.lightboxPanel)
                }
                #expect(run.target.uiStore.lightbox == nil)
                #expect(closed.isEmpty, "\(closed.joined(separator: "\n"))")
            }
        }
    }

    @Test("A page that comes to show another person closes the lightbox")
    func anotherPersonsHeadClosesTheLightbox() async throws {
        let gallery = Self.pictures([Self.kept(["main", "second"])])
        try await Self.open(photo: true, gallery: gallery) { run in
            try await run.withKeyFocus {
                try await run.openLightbox(showing: Self.keptCaption)

                // The person merged into another one on another device, whose
                // head this page's read then answers with.
                run.handle.fakePeople.publishHead(
                    BridgePersonHead(
                        personId: "survivor",
                        name: "Survivor",
                        picture: nil,
                        alsoKnownAs: nil,
                        linked: [],
                        unlinked: []
                    ),
                    for: Self.personId
                )
                try await run.settled("the lightbox to close") {
                    run.target.uiStore.lightbox == nil
                }
            }
        }
    }

    @Test("A person who leaves the library closes the lightbox")
    func aRemovedPersonClosesTheLightbox() async throws {
        let gallery = Self.pictures([Self.kept(["main", "second"])])
        try await Self.open(photo: true, gallery: gallery) { run in
            try await run.withKeyFocus {
                try await run.openLightbox(showing: Self.keptCaption)
                run.handle.fakePeople.publishHead(nil, for: Self.personId)
                try await run.settled("the lightbox to close") {
                    run.target.uiStore.lightbox == nil
                }
            }
        }
    }

    @Test("The page of another person closes the lightbox")
    func thePageOfAnotherPersonClosesTheLightbox() async throws {
        let gallery = Self.pictures([Self.kept(["main", "second"])])
        try await Self.open(photo: true, gallery: gallery) { run in
            try await run.withKeyFocus {
                try await run.openLightbox(showing: Self.keptCaption)
                run.target.uiStore.openPerson(
                    FakePeopleState.personId("Composer 01")
                )
                try await run.settled("the lightbox to close") {
                    run.target.uiStore.lightbox == nil
                }
                #expect(
                    run.handle.fakePeople.endedGalleries(of: Self.personId) == 1
                )
            }
        }
    }
}

extension PersonLightboxTests {
    /// Opens the artist's page in the main window, with a head that has a
    /// picture and links a record as given, over a core whose lightbox read
    /// answers `gallery`, and runs `body` on it.
    private static func open(
        photo: Bool,
        linked: Bool = true,
        gallery: BridgePersonGallery,
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        let bytes = try PngFixture.bytes(width: 64, height: 64)
        try await GridWindow.openFake(
            .landscape,
            handle: PeopleWindow.handle(
                keptImage: bytes,
                sourceImage: bytes,
                change: { people in
                    people.persons[0].head.picture = photo ? image("main") : nil
                    people.persons[0].head.linked =
                        linked
                        ? [
                            BridgeLinkedRecord(
                                catalog: .musicBrainz,
                                recordId: "record",
                                url: "https://example.com/record"
                            )
                        ] : []
                    people.persons[0].gallery = gallery
                }
            )
        ) { run in
            run.target.uiStore.openPerson(personId)
            try await run.settled("the artist's page") {
                try run.listsHeading("Albums")
            }
            try await body(run)
        }
    }

    private static func image(_ id: String) -> BridgeImageRef {
        BridgeImageRef(id: id, version: "1", imageType: .personPicture)
    }

    private static func kept(_ ids: [String]) -> BridgePersonGalleryGroup {
        .library(pictures: ids.map { picture($0, .kept(image: image($0))) })
    }

    /// Wikimedia Commons' one picture.
    private static let commons = BridgePersonGalleryGroup.source(
        source: .commons,
        pictures: [
            picture(
                "commons",
                .source(source: .commons, url: "https://example.com/commons")
            )
        ]
    )

    private static func picture(_ id: String, _ image: BridgePersonGalleryImage)
        -> BridgePersonGalleryPicture
    {
        BridgePersonGalleryPicture(
            id: id,
            image: image,
            discogsPage: nil,
            neighbours: nil
        )
    }

    /// The gallery of `groups`, each picture with its neighbours, open on the
    /// first.
    private static func pictures(_ groups: [BridgePersonGalleryGroup])
        -> BridgePersonGallery
    {
        let ids = groups.flatMap { $0.pictures.map(\.id) }
        var place = 0
        func linked(_ pictures: [BridgePersonGalleryPicture])
            -> [BridgePersonGalleryPicture]
        {
            guard ids.count > 1 else { return pictures }
            return pictures.map { picture in
                var picture = picture
                picture.neighbours = BridgePersonGalleryNeighbours(
                    previous: ids[(place + ids.count - 1) % ids.count],
                    next: ids[(place + 1) % ids.count]
                )
                place += 1
                return picture
            }
        }
        let groups = groups.map { group -> BridgePersonGalleryGroup in
            switch group {
            case .library(let pictures): .library(pictures: linked(pictures))
            case .source(let source, let pictures):
                .source(source: source, pictures: linked(pictures))
            case .waiting: group
            }
        }
        return .pictures(
            groups: groups,
            opensOn: groups[0].pictures[0],
            showsStrip: ids.count > 1
                || groups.contains(where: \.pictures.isEmpty),
            keepsDiscogsLine: false
        )
    }
}

extension HarnessWindow {
    /// The view that draws the lightbox's picture; nil while it shows none.
    fileprivate var zoomIfShown: ZoomScrollView? {
        popover?.contentView?.firstDescendant(ofType: ZoomScrollView.self)
    }

    /// The id of the picture the person's lightbox shows; nil without one.
    fileprivate var shownPicture: String? {
        guard case .person(let lightbox) = target.uiStore.lightbox,
            case .pictures(let pictures) = lightbox.content
        else { return nil }
        return pictures.shown.id
    }

    /// Presses the round picture of the artist's page.
    fileprivate func pressPhoto() throws {
        try pressElement { $0 == "Artist" }
    }

    /// Opens the lightbox from the page's round picture and returns once it
    /// says `words`.
    fileprivate func openLightbox(showing words: String) async throws {
        try pressPhoto()
        try await openPopover()
        try await settled("the lightbox to say \(words)") {
            try lightboxSays(words)
        }
    }

    /// The panel the lightbox is in, over the window.
    fileprivate var lightboxPanel: NSWindow {
        get throws { try #require(popover, "no lightbox is open") }
    }

    /// Whether a text of the lightbox reads `words`, as its caption does. The
    /// strip's thumbnails go by the same words, as the names of buttons.
    fileprivate func captionReads(_ words: String) throws -> Bool {
        try AccessibilityTree.layerNodes(in: lightboxPanel)
            .contains { $0.textWords == words }
    }

    /// Whether a text or a control's name of the lightbox starts with
    /// `words`; false while no lightbox is open.
    fileprivate func lightboxSays(_ words: String) throws -> Bool {
        guard let popover else { return false }
        return try layerWords(in: popover).contains { $0.hasPrefix(words) }
    }
}
