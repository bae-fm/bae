import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The lightbox answers the person, and shows why a picture did not load.
@MainActor
@Suite("Lightbox")
struct MacLightboxTests {
    private static let pair = ["front.jpg", "back.jpg"]
    private static let discogsPage = URL(
        string: "https://www.discogs.com/release/1"
    )
    private static let busy = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "busy"
    )

    @Test(
        "Discogs' data notice opens the page with the picture and leaves the lightbox open"
    )
    func theDiscogsNoticeOpensThePageWithThePicture() async throws {
        let page = try #require(Self.discogsPage)
        try await LightboxStage.open(
            Self.pair,
            discogsPages: ["front.jpg": page]
        ) { stage in
            let notice = try stage.component.element(bridgeDiscogsDataNotice())

            try await stage.component.interact(.lightbox(.clickDiscogsNotice)) {
                try stage.click(at: notice.center(in: stage.window))
            }
            #expect(stage.openedLinks.addresses == [page])
            #expect(stage.shown.dismissals == 0)
        }
    }

    @Test(
        "The notice goes with its picture, and the next picture keeps the same size and place"
    )
    func theNoticeFollowsTheShownPicture() async throws {
        try await LightboxStage.open(
            Self.pair,
            discogsPages: ["front.jpg": try #require(Self.discogsPage)]
        ) { stage in
            let picture = try stage.picture
            try #expect(stage.says(bridgeDiscogsDataNotice()))
            let forward = try #require(stage.arrows().last)

            try await stage.component.interact(
                .lightbox(.clickForwardArrow),
                callNames: ["fetchReleaseImageBytes"]
            ) {
                try stage.click(at: forward)
            }
            try #expect(!stage.says(bridgeDiscogsDataNotice()))
            try #expect(stage.picture == picture)
        }
    }

    @Test("A click beside the picture closes the lightbox")
    func aClickBesideThePictureClosesTheLightbox() async throws {
        try await LightboxStage.open(Self.pair) { stage in
            let middle = try stage.middle
            let beside = try stage.besidePicture

            try await stage.component.interact(.lightbox(.clickPicture)) {
                try stage.click(at: middle)
            }
            #expect(stage.shown.dismissals == 0)

            try await stage.component.interact(.lightbox(.clickBesidePicture)) {
                try stage.click(at: beside)
            }
            #expect(stage.shown.dismissals == 1)
            #expect(stage.zoomIfShown == nil)
        }
    }

    @Test("A click beside the thumbnails closes the lightbox once")
    func aClickBesideTheThumbnailsClosesTheLightboxOnce() async throws {
        try await LightboxStage.open(Self.pair) { stage in
            // The caption names the shown picture, so the other one is its
            // thumbnail's alone.
            let thumbnail = try stage.component.element("back.jpg")
            let beside = CGPoint(
                x: 20,
                y: thumbnail.center(in: stage.window).y
            )

            try await stage.component.interact(
                .lightbox(.clickBesideThumbnails)
            ) {
                try stage.click(at: beside)
            }
            #expect(stage.shown.dismissals == 1)
        }
    }

    @Test("A failed tile shows why, and Retry shows the picture fitted")
    func aFailedTileShowsWhyAndRetryFitsThePicture() async throws {
        try await LightboxStage.open(tileFailure: Self.busy) { stage in
            let fitted = try stage.picture
            try stage.doubleClick(at: try stage.middle)
            try await stage.component.settle()
            try #expect(stage.says("Retry"))
            #expect(stage.zoomIfShown == nil)

            stage.handle.seedPictureTileFailure(nil)
            try await stage.component.interact(.lightbox(.retryZoom)) {
                try stage.component.click("Retry")
            }
            try #expect(stage.picture == fitted)
            try #expect(stage.zoom.magnification == 1)
        }
    }

    @Test("A lightbox of one picture has no arrows and no strip")
    func aLonePictureHasNoArrowsOrStrip() async throws {
        try await LightboxStage.open { stage in
            #expect(stage.zoomIfShown != nil)
            try #expect(stage.arrows().isEmpty)
            try #expect(stage.buttons() == ["Close"])
            try #expect(!stage.says("Images"), "no strip names its source")
        }
    }

    @Test("The forward arrow shows the next picture and its name")
    func anArrowShowsThePictureBeside() async throws {
        try await LightboxStage.open(Self.pair) { stage in
            try #expect(stage.says("front.jpg"))
            let forward = try #require(stage.arrows().last)

            try await stage.component.interact(
                .lightbox(.clickForwardArrow),
                callNames: ["fetchReleaseImageBytes"]
            ) {
                try stage.click(at: forward)
            }
            #expect(stage.shown.current == "back.jpg")
            // The caption now names it, and its thumbnail beside it.
            try #expect(
                stage.component.elements()
                    .count {
                        $0.textWords == "back.jpg"
                    } == 1
            )
            #expect(stage.shown.dismissals == 0)
        }
    }

    @Test("Close closes the lightbox")
    func closeClosesTheLightbox() async throws {
        try await LightboxStage.open(Self.pair) { stage in
            try await stage.component.interact(.lightbox(.clickClose)) {
                try stage.component.click("Close")
            }
            #expect(stage.shown.dismissals == 1)
            #expect(stage.zoomIfShown == nil)
        }
    }

    @Test("Retry loads a picture that failed, and Escape then closes")
    func retryLoadsThePictureAgain() async throws {
        try await LightboxStage.open(pictureFailure: Self.busy) { stage in
            #expect(stage.zoomIfShown == nil)
            stage.handle.seedReleaseImageFailure(nil)

            try await stage.component.interact(
                .lightbox(.retryLoad),
                callNames: ["fetchReleaseImageBytes"]
            ) {
                try stage.component.click("Retry")
            }
            #expect(stage.zoomIfShown != nil)
            #expect(stage.shown.dismissals == 0)

            try await stage.component.interact(.lightbox(.pressEscape)) {
                try stage.press(.escape)
            }
            #expect(stage.shown.dismissals == 1)
        }
    }

    @Test(
        "The arrows and Escape work after an arrow takes Retry away",
        AppHost.foreground
    )
    func anArrowFromRetryKeepsTheKeys() async throws {
        try await LightboxStage.open(Self.pair, pictureFailure: Self.busy) {
            stage in
            try await stage.withRetryFocused {
                // The next picture loads, so no Retry takes this one's place.
                stage.handle.seedReleaseImageFailure(nil)

                try await stage.component.interact(
                    .lightbox(.pressForwardArrowKey),
                    callNames: ["fetchReleaseImageBytes"]
                ) {
                    try stage.press(.rightArrow)
                }
                #expect(stage.shown.current == "back.jpg")
                #expect(stage.zoomIfShown != nil)
                #expect(stage.shown.dismissals == 0)

                try stage.press(.leftArrow)
                try await stage.component.settle()
                #expect(stage.shown.current == "front.jpg")

                try await stage.component.interact(.lightbox(.pressEscape)) {
                    try stage.press(.escape)
                }
                #expect(stage.shown.dismissals == 1)
            }
        }
    }

    @Test(
        "Escape works after Space on Retry loads the picture",
        AppHost.foreground
    )
    func aRetryBySpaceKeepsTheKeys() async throws {
        try await LightboxStage.open(pictureFailure: Self.busy) { stage in
            try await stage.withRetryFocused {
                stage.handle.seedReleaseImageFailure(nil)

                try await stage.component.interact(
                    .lightbox(.retryLoad),
                    callNames: ["fetchReleaseImageBytes"]
                ) {
                    try stage.press(.space)
                }
                #expect(stage.zoomIfShown != nil)
                #expect(stage.shown.dismissals == 0)

                try await stage.component.interact(.lightbox(.pressEscape)) {
                    try stage.press(.escape)
                }
                #expect(stage.shown.dismissals == 1)
            }
        }
    }

    @Test("A larger window keeps the picture until its new size arrives")
    func aLargerWindowKeepsThePictureUntilItsNewSizeArrives() async throws {
        try await LightboxStage.open(
            pixels: CGSize(width: 2048, height: 2048)
        ) { stage in
            let before = try stage.copyPixels

            try await stage.component.interact(
                .lightbox(.resizeWindow),
                callNames: ["fetchReleaseImageBytes"]
            ) {
                stage.window.setContentSize(NSSize(width: 1000, height: 750))
                try await stage.taken()
                try #expect(stage.copyPixels == before)
                try #expect(!stage.says("Loading the image…"))
            }
            try #expect(stage.copyPixels > before)
        }
    }

    @Test("A picture that fails at a new size says why")
    func aPictureThatFailsAtANewSizeSaysWhy() async throws {
        try await LightboxStage.open(
            pixels: CGSize(width: 2048, height: 2048)
        ) { stage in
            stage.handle.seedReleaseImageFailure(Self.busy)

            try await stage.component.interact(
                .lightbox(.failAtANewSize),
                callNames: ["fetchReleaseImageBytes"]
            ) {
                stage.window.setContentSize(NSSize(width: 1000, height: 750))
            }

            try #expect(stage.says("Could not load the image"))
            try #expect(stage.says("Retry"))
            #expect(stage.zoomIfShown == nil)
        }
    }

    @Test("Space leaves the lightbox open")
    func spaceOnTheLightboxLeavesItOpen() async throws {
        try await LightboxStage.open(Self.pair) { stage in
            try await stage.component.interact(.lightbox(.pressSpace)) {
                try stage.press(.space)
            }
            #expect(stage.shown.dismissals == 0)
            #expect(stage.zoomIfShown != nil)
        }
    }
}
