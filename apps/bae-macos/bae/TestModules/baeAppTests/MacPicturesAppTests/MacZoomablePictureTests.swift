import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import Testing
import VisionKit

@testable import BaeKitViews
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The lightbox's zoomed picture moves by a drag or a scroll, and Live Text
/// reads a picture of what of it is on screen.
@MainActor
@Suite("Zoomed picture")
struct MacZoomablePictureTests {
    /// A drag of 30 points right and 20 down the screen, in the window's
    /// coordinates.
    private static let move = CGSize(width: 30, height: -20)

    @Test("A drag moves a zoomed picture, and a scroll moves it back")
    func aZoomedPicturePansByADragAndAWheel() async throws {
        try await withZoomedPicture { stage in
            let zoomed = try stage.picture
            let middle = try stage.middle

            // Two moves, each settled, so that work done again on each
            // move passes a view's budget.
            try await stage.component.interact(.picture(.dragZoomedPicture)) {
                try stage.send(.leftMouseDown, at: middle)
                let halfway = CGSize(
                    width: Self.move.width / 2,
                    height: Self.move.height / 2
                )
                try stage.send(
                    .leftMouseDragged,
                    at: middle.moved(by: halfway)
                )
                try await stage.component.settle()
                try stage.send(
                    .leftMouseDragged,
                    at: middle.moved(by: Self.move)
                )
                try await stage.component.settle()
                try stage.send(.leftMouseUp, at: middle.moved(by: Self.move))
            }
            try expect(stage.picture, at: zoomed.origin.moved(by: Self.move))

            try await stage.component.interact(.picture(.scrollZoomedPicture)) {
                try HostedInput.sendScroll(
                    CGSize(
                        width: -Self.move.width,
                        height: -Self.move.height
                    ),
                    at: middle,
                    in: stage.window
                )
            }
            try expect(stage.picture, at: zoomed.origin)
        }
    }

    @Test("A drag from beside a zoomed picture leaves it where it is")
    func aDragFromBesideThePictureLeavesAZoomedPictureWhereItIs()
        async throws
    {
        // A tall picture leaves room beside it at twice its fitted size.
        try await withZoomedPicture(
            pixels: CGSize(width: 32, height: 64),
            levels: LightboxStage.oneTile(width: 128, height: 256)
        ) { stage in
            let zoomed = try stage.picture
            let middle = try stage.middle
            let beside = try stage.besidePicture

            // A drag that ends beside the picture is no click there.
            try stage.send(.leftMouseDown, at: middle)
            try stage.send(.leftMouseDragged, at: beside)
            try stage.send(.leftMouseUp, at: beside)
            try await stage.component.settle()
            try #expect(stage.picture == zoomed)
            #expect(stage.shown.dismissals == 0)

            try await stage.component.interact(
                .picture(.dragBesideZoomedPicture)
            ) {
                try stage.send(.leftMouseDown, at: beside)
                try stage.send(.leftMouseDragged, at: middle)
                try stage.send(
                    .leftMouseDragged,
                    at: middle.moved(by: Self.move)
                )
            }
            try #expect(stage.picture == zoomed)

            // A press and release beside the picture is a click there.
            try stage.send(.leftMouseUp, at: beside)
            #expect(stage.shown.dismissals == 1)
        }
    }

    @Test("A drag from an arrow over a zoomed picture leaves it where it is")
    func aPressOnAnArrowOverAZoomedPictureLeavesItWhereItIs() async throws {
        try await withZoomedPicture(["front.jpg", "back.jpg"]) { stage in
            let zoomed = try stage.picture
            let arrow = try #require(stage.arrows().last)
            let zoom = try stage.zoom
            try #require(
                zoom.convert(zoom.bounds, to: nil).contains(arrow),
                "the arrow lies over the picture"
            )

            // The button stays down, so that the arrow is not yet clicked.
            try await stage.component.interact(
                .picture(.dragArrowOverZoomedPicture)
            ) {
                try stage.send(.leftMouseDown, at: arrow)
                try stage.send(
                    .leftMouseDragged,
                    at: arrow.moved(by: Self.move)
                )
            }
            try #expect(stage.picture == zoomed)
            try stage.send(.leftMouseUp, at: arrow.moved(by: Self.move))
        }
    }

    private func expect(_ shown: CGRect, at origin: CGPoint) {
        #expect(
            abs(shown.minX - origin.x) < 1 && abs(shown.minY - origin.y) < 1,
            "\(shown) is not at \(origin)"
        )
    }

    /// Opens the lightbox on the first of the pictures `names` names and
    /// double-clicks its middle, which zooms it to twice its fitted size.
    private func withZoomedPicture(
        _ names: [String] = ["front.jpg"],
        pixels: CGSize = CGSize(width: 64, height: 64),
        levels: BridgePictureTiles = LightboxStage.oneTile(
            width: 256,
            height: 256
        ),
        _ body: (LightboxStage) async throws -> Void
    ) async throws {
        try await LightboxStage.open(
            names,
            pixels: pixels,
            levels: levels
        ) { stage in
            try stage.doubleClick(at: try stage.middle)
            try await stage.component.settle()
            try #require(stage.zoom.magnification == 2)
            try await body(stage)
        }
    }
}

extension MacZoomablePictureTests {
    @Test(
        "The picture of what is on screen has each tile in its place over the fitted copy"
    )
    func composesEachLayerScaledIntoItsPlaceOverTheEarlier() async throws {
        let zoom = try viewOfAWhiteCopy()
        let source = try await showRedRightTile(on: zoom.picture)
        defer { source.close() }

        // Zoomed twice about the middle, the screen shows the middle half of
        // the picture each way, and the copy reaches past it.
        zoom.setMagnification(2, centeredAt: CGPoint(x: 2, y: 1))
        let (area, screen) = try #require(zoom.composeScreen())
        #expect(area == CGRect(x: 1, y: 0.5, width: 2, height: 1))
        try #require(screen.width == 4 && screen.height == 2)
        let bytes = try #require(screen.dataProvider?.data as Data?)
        let rows = (0..<screen.height)
            .map { row in
                let start = row * screen.bytesPerRow
                return Array(bytes[start..<start + screen.width * 4])
            }
        let halves: [UInt8] = [
            255, 255, 255, 255, 255, 255, 255, 255,
            255, 0, 0, 255, 255, 0, 0, 255,
        ]
        #expect(rows == [halves, halves])
    }

    /// The view that zooms a white copy of two pixels, fitted to a stage 4 by
    /// 2 points, on a display of one pixel a point.
    private func viewOfAWhiteCopy() throws -> ZoomScrollView {
        let png = try PngFixture.bytes(
            width: 2,
            height: 1,
            color: CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 1)
        )
        let white = try #require(NSBitmapImageRep(data: png)?.cgImage)
        let zoom = ZoomScrollView(
            fit: DecodedImage(
                image: NSImage(
                    cgImage: white,
                    size: NSSize(width: 2, height: 1)
                ),
                bitmap: white
            )
        )
        zoom.frame = CGRect(x: 0, y: 0, width: 4, height: 2)
        zoom.layoutSubtreeIfNeeded()
        zoom.picture.backingScale = 1
        return zoom
    }

    /// Gives `picture` its own 4 by 2 pixels in two tiles, and returns their
    /// source once the right one, a red tile, is here. The left one is not.
    private func showRedRightTile(on picture: ZoomedPictureView)
        async throws -> PictureTileSource
    {
        let red = try PngFixture.bytes(
            width: 2,
            height: 2,
            color: CGColor(srgbRed: 1, green: 0, blue: 0, alpha: 1)
        )
        let (arrivals, arrived) = AsyncStream.makeStream(of: Void.self)
        let source = PictureTileSource(
            picture: .remote(
                image: BridgeRemoteImageSet(
                    url: "https://images.example/front.png",
                    downscaled: []
                )
            ),
            images: ImageStore(fetchPictureTile: { _, _, _, _ in red }),
            bugReporter: .recording(),
            levelsArrived: { _ in },
            tileArrived: { _ in arrived.yield() },
            failed: { _ in arrived.finish() }
        )
        picture.tiles.source = source
        picture.levelsArrived(
            BridgePictureTiles(
                tileEdge: 2,
                levels: [
                    BridgeTileLevel(width: 4, height: 2, columns: 2, rows: 1)
                ]
            )
        )
        source.request(PictureTileKey(level: 0, x: 1, y: 0))
        var arrival = arrivals.makeAsyncIterator()
        try #require(await arrival.next() != nil, "the tile failed")
        return source
    }
}

/// Zooming the picture, and reading the text of what of it is on screen.
extension MacZoomablePictureTests {
    @Test("A picture whose text cannot be read has none to select")
    func aPictureWhoseTextCannotBeReadHasNoneToSelect() async throws {
        var reads = 0
        let load = LightboxImageLoad(
            textReader: LiveTextReader { _ in
                reads += 1
                throw UnreadableText()
            }
        )
        try await LightboxStage.open(load: load) { stage in
            #expect(reads == 1)
            try #expect(overlay(in: stage).analysis == nil)
            try #expect(!stage.says("Could not load the image"))
            let middle = try stage.middle

            var zoomed = CGRect.zero
            try await stage.component.interact(
                .lightbox(.zoomAndDragUnreadPicture),
                callNames: ["pictureTiles", "pictureTile"]
            ) {
                try stage.doubleClick(at: middle)
                try await stage.component.settle()
                zoomed = try stage.picture
                try stage.drag(from: middle, by: Self.move)
            }
            try expect(stage.picture, at: zoomed.origin.moved(by: Self.move))
        }
    }

    @Test(
        "A zoomed picture is read once it rests and its tiles are here, and each pan starts the rest again"
    )
    func aZoomedPictureIsReadOnceItRestsAndItsTilesAreHere() async throws {
        let clock = ManualClock()
        let rasters = Recorded<[[Int]]>([])
        let load = LightboxImageLoad(
            textReader: LiveTextReader { image in
                rasters.change { $0.append([image.width, image.height]) }
                return nil
            }
        )
        try await LightboxStage.open(load: load, clock: clock) { stage in
            #expect(rasters.value == [[64, 64]], "the fitted copy is read")
            let middle = try stage.middle

            try await stage.component.interact(
                .lightbox(.zoomBeforeTiles),
                callNames: ["pictureTiles", "pictureTile"]
            ) {
                try stage.doubleClick(at: middle)
                try await stage.taken()
                // The double-click's zoom has ended, and its rest may have yet
                // to begin.
                try await clock.untilSleepIsPending()
                // The levels arrive, which starts the rest again, and their
                // tile stays in the fake.
                let rests = clock.sleepsBegun
                #expect(stage.line.handOnNext())
                try await clock.untilSleeps(begun: rests + 1)
                // Each move of the zoom the levels start begins the rest again.
                try await stage.taken()
                try await clock.untilSleepIsPending()
                clock.advance(by: .milliseconds(300))
                try await stage.taken()
                #expect(
                    rasters.value == [[64, 64]],
                    "a rested picture waits for its tiles"
                )
            }
            try await Wait.until("what is on screen to be read") {
                rasters.value.count == 2
            }
            let screen = rasters.value[1]
            #expect(screen != [64, 64])

            let pan = CGSize(width: -30, height: -20)
            for _ in 1...2 {
                let rests = clock.sleepsBegun
                try HostedInput.sendScroll(pan, at: middle, in: stage.window)
                try await clock.untilSleeps(begun: rests + 1)
                clock.advance(by: .milliseconds(200))
                try await stage.component.settle()
            }
            #expect(
                rasters.value.count == 2,
                "the rest counts from the last pan"
            )
            clock.advance(by: .milliseconds(100))
            try await Wait.until("what the pans left on screen to be read") {
                rasters.value.count == 3
            }
            #expect(rasters.value == [[64, 64], screen, screen])
        }
    }

    @Test(
        "The fitted copy's text stays until the zoomed screen is read, and goes when that reading fails"
    )
    func aZoomedScreenThatCannotBeReadHasNoTextToSelect() async throws {
        let analysis = try await analysisOfABlankPicture()
        let clock = ManualClock()
        let reads = Counter()
        let load = LightboxImageLoad(
            textReader: LiveTextReader { _ in
                guard reads.increment() == 1 else { throw UnreadableText() }
                return analysis
            }
        )
        try await LightboxStage.open(load: load, clock: clock) { stage in
            try #expect(overlay(in: stage).analysis === analysis)
            let middle = try stage.middle

            try await stage.component.interact(
                .lightbox(.zoomToUnreadableScreen),
                callNames: ["pictureTiles", "pictureTile"]
            ) {
                try stage.doubleClick(at: middle)
                try await stage.taken()
                // The double-click's zoom has ended, and its rest may have yet
                // to begin.
                try await clock.untilSleepIsPending()
                // The levels arrive, which starts the rest again.
                let rests = clock.sleepsBegun
                #expect(stage.line.handOnNext())
                try await clock.untilSleeps(begun: rests + 1)
                try await stage.component.settle()
                try #expect(overlay(in: stage).analysis === analysis)
                #expect(reads.count == 1)
                try await clock.untilSleepIsPending()
                clock.advance(by: .milliseconds(300))
            }
            try await Wait.until("what is on screen to be read") {
                reads.count == 2
            }
            try #expect(overlay(in: stage).analysis == nil)
            try #expect(!stage.says("Could not load the image"))

            let zoomed = try stage.picture
            try stage.drag(from: middle, by: Self.move)
            try await stage.component.settle()
            try expect(stage.picture, at: zoomed.origin.moved(by: Self.move))
        }
    }

    @Test("A zoomed picture keeps its zoom and place when its new size arrives")
    func aZoomedPictureKeepsItsZoomAndPlaceWhenItsNewSizeArrives()
        async throws
    {
        try await LightboxStage.open(
            pixels: CGSize(width: 2048, height: 2048),
            levels: LightboxStage.oneTile(width: 4096, height: 4096)
        ) { stage in
            try stage.doubleClick(at: try stage.middle)
            try await stage.component.settle()
            let pixels = try stage.copyPixels
            var magnification: CGFloat = 0
            var place = CGRect.zero

            try await stage.component.interact(
                .lightbox(.resizeZoomedWindow),
                callNames: [
                    "feedPictureReadShare", "fetchReleaseImageBytes",
                ]
            ) {
                stage.window.setContentSize(NSSize(width: 1000, height: 750))
                try await stage.taken()
                try #expect(stage.copyPixels == pixels)
                magnification = try stage.zoom.magnification
                place = try stage.picture
            }
            try #expect(stage.copyPixels > pixels)
            #expect(magnification > 1)
            try #expect(stage.zoom.magnification == magnification)
            try #expect(stage.picture == place)
        }
    }

    @Test(
        "A pan before the picture's size arrives leaves the double-click's zoom to grow"
    )
    func aPanBeforeTheLevelsLeavesTheDoubleClicksZoomToGrow() async throws {
        // Its own pixels reach past twice its fitted size.
        try await LightboxStage.open(
            levels: LightboxStage.oneTile(width: 4096, height: 4096)
        ) { stage in
            let fitted = try stage.picture
            let middle = try stage.middle

            try await stage.component.interact(
                .lightbox(.zoomAndDragBeforeSize),
                callNames: ["pictureTiles", "pictureTile"]
            ) {
                try stage.doubleClick(at: middle)
                // The levels stay in the fake.
                try await stage.taken()
                try #expect(stage.zoom.magnification == 2)
                let zoomed = try stage.picture
                try stage.drag(from: middle, by: Self.move)
                try await stage.taken()
                try expect(
                    stage.picture,
                    at: zoomed.origin.moved(by: Self.move)
                )
            }
            let ownPixels =
                4096 / (fitted.width * stage.window.backingScaleFactor)
            try #expect(abs(stage.zoom.magnification - ownPixels) < 0.01)
        }
    }

    @Test("The next picture is fitted after a zoom of the one before")
    func anotherPictureIsFitted() async throws {
        try await LightboxStage.open(["front.jpg", "back.jpg"]) { stage in
            let fitted = try stage.picture
            try stage.doubleClick(at: try stage.middle)
            try await stage.component.settle()
            try #require(stage.zoom.magnification == 2)

            try await stage.component.interact(
                .lightbox(.showNextAfterZoom),
                callNames: [
                    "feedPictureReadShare", "fetchReleaseImageBytes",
                ]
            ) {
                try stage.press(.rightArrow)
            }
            #expect(stage.shown.current == "back.jpg")
            try #expect(stage.zoom.magnification == 1)
            try #expect(stage.picture == fitted)
        }
    }

    @Test(
        "A zoom past the limit that the picture's size sets stays, and a pinch goes no higher"
    )
    func theLevelsLeaveAZoomPastTheirLimit() async throws {
        // A picture with few more pixels than the stage shows of it, which
        // a pinch stops at twice its fitted size.
        try await LightboxStage.open { stage in
            let middle = try stage.middle
            let zoom = try stage.zoom

            try await stage.component.interact(
                .lightbox(.pinchBeforeSize),
                callNames: ["pictureTiles", "pictureTile"]
            ) {
                // The levels stay in the fake while the pinch runs.
                try await pinch(by: 7, at: middle, of: zoom)
                #expect(zoom.magnification == 8)
            }
            #expect(zoom.magnification == 8)

            try await pinch(by: 0.5, at: middle, of: zoom)
            #expect(zoom.magnification == 8)
        }
    }

    /// Pinches `zoom` by `amount` at `point`, and returns once the pinch
    /// ended, the spring back from a limit that it stretched past included.
    private func pinch(
        by amount: CGFloat,
        at point: CGPoint,
        of zoom: ZoomScrollView
    ) async throws {
        let window = try #require(zoom.window)
        let ends = PinchEnds()
        let observer = NotificationCenter.default.addObserver(
            forName: NSScrollView.didEndLiveMagnifyNotification,
            object: zoom,
            queue: nil
        ) { _ in
            MainActor.assumeIsolated { ends.count += 1 }
        }
        defer { NotificationCenter.default.removeObserver(observer) }
        try HostedInput.pinch(by: amount, at: point, in: window)
        try await Wait.until(
            "the pinch to end",
            notices: [
                Wait.Notice(
                    NSScrollView.didEndLiveMagnifyNotification,
                    of: zoom
                )
            ]
        ) { ends.count > 0 }
    }

    /// Live Text's overlay over the shown picture.
    private func overlay(in stage: LightboxStage) throws
        -> ImageAnalysisOverlayView
    {
        try #require(
            stage.component.host.firstDescendant(
                ofType: ImageAnalysisOverlayView.self
            )
        )
    }

    /// An analysis for the overlay to hold, of a blank picture, made with no
    /// recognition of text.
    private func analysisOfABlankPicture() async throws -> ImageAnalysis {
        let png = try PngFixture.bytes(width: 64, height: 64)
        let blank = try #require(NSBitmapImageRep(data: png)?.cgImage)
        return try await ImageAnalyzer()
            .analyze(
                blank,
                orientation: .up,
                configuration: ImageAnalyzer.Configuration([
                    .machineReadableCode
                ])
            )
    }
}

/// How many pinches of a zoomed picture ended.
@MainActor
private final class PinchEnds {
    var count = 0
}

/// A reading of a picture's text that fails.
private struct UnreadableText: Error {}
