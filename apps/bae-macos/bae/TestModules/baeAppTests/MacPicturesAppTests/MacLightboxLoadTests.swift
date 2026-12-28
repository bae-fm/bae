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

/// How the lightbox loads its picture: the wait it shows, why a picture did
/// not load, and the new size a larger window asks for.
@MainActor
@Suite("Lightbox loads")
struct MacLightboxLoadTests {
    @Test("A failed tile shows why, and Retry shows the picture fitted")
    func aFailedTileShowsWhyAndRetryFitsThePicture() async throws {
        try await LightboxStage.open(tileFailure: LightboxStage.busy) { stage in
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

    @Test(
        "The lightbox's ring follows the picture's read, and Retry starts with none"
    )
    func theLightboxRingFollowsThePicturesReadAndRetryStartsWithNone()
        async throws
    {
        try await LightboxStage.open(
            pictureFailure: LightboxStage.busy,
            holdingPictureRead: true
        ) { stage in
            @MainActor
            func deliver(_ share: Double) async throws {
                // The lightbox shows one picture.
                let stream = try #require(
                    stage.handle.pictureReadShares.value.values.first
                )
                stream.deliver([ShareChange(key: Data(), value: share)])
                try await Wait.untilLaidOut(stage.component.host) {
                    stage.ringFilled == share
                }
            }
            /// Answers the picture read that waits.
            @MainActor
            func answerRead() async throws {
                let handed = stage.line.handOnHeld(
                    call: "fetchReleaseImageBytes"
                )
                #expect(handed)
                try await stage.component.settle()
            }
            #expect(stage.ringFilled == 0.25)
            try await deliver(0.4)
            try await answerRead()
            try #expect(stage.says("Retry"))

            stage.handle.seedReleaseImageFailure(nil)
            try stage.component.click("Retry")
            try await stage.component.settle()
            #expect(stage.ringFilled == 0.25)
            try await deliver(0.6)
            try await answerRead()
            #expect(stage.zoomIfShown != nil)
            #expect(stage.ringFilled == nil)

            // Each load followed the read of the picture in its stage's size.
            let followed = stage.line.calls.all.filter {
                $0.name == "feedPictureReadShare"
            }
            #expect(followed.count == 2)
            #expect(followed.first == followed.last)
            #expect(
                followed.first?.arguments.contains("front.jpg") == true,
                "followed \(followed)"
            )
        }
    }

    @Test("Retry loads a picture that failed, and Escape then closes")
    func retryLoadsThePictureAgain() async throws {
        try await LightboxStage.open(pictureFailure: LightboxStage.busy) {
            stage in
            #expect(stage.zoomIfShown == nil)
            stage.handle.seedReleaseImageFailure(nil)

            try await stage.component.interact(
                .lightbox(.retryLoad),
                callNames: [
                    "feedPictureReadShare", "fetchReleaseImageBytes",
                ]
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

    @Test("A larger window keeps the picture until its new size arrives")
    func aLargerWindowKeepsThePictureUntilItsNewSizeArrives() async throws {
        try await LightboxStage.open(
            pixels: CGSize(width: 2048, height: 2048)
        ) { stage in
            let before = try stage.copyPixels

            try await stage.component.interact(
                .lightbox(.resizeWindow),
                callNames: [
                    "feedPictureReadShare", "fetchReleaseImageBytes",
                ]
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
            stage.handle.seedReleaseImageFailure(LightboxStage.busy)

            try await stage.component.interact(
                .lightbox(.failAtANewSize),
                callNames: [
                    "feedPictureReadShare", "fetchReleaseImageBytes",
                ]
            ) {
                stage.window.setContentSize(NSSize(width: 1000, height: 750))
            }

            try #expect(stage.says("Could not load the image"))
            try #expect(stage.says("Retry"))
            #expect(stage.zoomIfShown == nil)
        }
    }
}
