import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import Testing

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
        try await withZoomedPicture(pixels: CGSize(width: 64, height: 64)) {
            stage in
            let zoomed = stage.shown
            let middle = stage.middle

            // Two moves, each settled, so that work done again on each
            // move passes a view's budget.
            try await stage.interact(.dragZoomedPicture) {
                try stage.send(.leftMouseDown, at: middle)
                let halfway = CGSize(
                    width: Self.move.width / 2,
                    height: Self.move.height / 2
                )
                try stage.send(
                    .leftMouseDragged,
                    at: middle.moved(by: halfway)
                )
                try await stage.settle()
                try stage.send(
                    .leftMouseDragged,
                    at: middle.moved(by: Self.move)
                )
                try await stage.settle()
                try stage.send(.leftMouseUp, at: middle.moved(by: Self.move))
            }
            expect(stage.shown, at: zoomed.origin.moved(by: Self.move))

            try await stage.interact(.scrollZoomedPicture) {
                try HostedInput.sendScroll(
                    CGSize(
                        width: -Self.move.width,
                        height: -Self.move.height
                    ),
                    at: middle,
                    in: stage.window
                )
            }
            expect(stage.shown, at: zoomed.origin)
        }
    }

    @Test("A drag from beside a zoomed picture leaves it where it is")
    func aDragFromBesideThePictureLeavesAZoomedPictureWhereItIs()
        async throws
    {
        // A tall picture leaves room beside it at twice its fitted size.
        try await withZoomedPicture(pixels: CGSize(width: 32, height: 64)) {
            stage in
            let zoomed = stage.shown
            let middle = stage.middle
            let box = stage.zoom.convert(stage.zoom.bounds, to: nil)
            let beside = CGPoint(x: (box.minX + zoomed.minX) / 2, y: middle.y)
            try #require(beside.x > box.minX && beside.x < zoomed.minX)

            // A drag that ends beside the picture is no click there.
            try stage.send(.leftMouseDown, at: middle)
            try stage.send(.leftMouseDragged, at: beside)
            try stage.send(.leftMouseUp, at: beside)
            try await stage.settle()
            #expect(stage.shown == zoomed)
            #expect(stage.dismissals() == 0)

            try await stage.interact(.dragBesideZoomedPicture) {
                try stage.send(.leftMouseDown, at: beside)
                try stage.send(.leftMouseDragged, at: middle)
                try stage.send(
                    .leftMouseDragged,
                    at: middle.moved(by: Self.move)
                )
            }
            #expect(stage.shown == zoomed)

            // A press and release beside the picture is a click there.
            try stage.send(.leftMouseUp, at: beside)
            #expect(stage.dismissals() == 1)
        }
    }

    @Test("A drag from an arrow over a zoomed picture leaves it where it is")
    func aPressOnAnArrowOverAZoomedPictureLeavesItWhereItIs() async throws {
        try await withZoomedPicture(
            pixels: CGSize(width: 64, height: 64),
            count: 2
        ) { stage in
            let zoomed = stage.shown
            let arrow = try stage.forwardArrow()
            try #require(
                stage.zoom.convert(stage.zoom.bounds, to: nil).contains(arrow),
                "the arrow lies over the picture"
            )

            // The button stays down, so that the arrow is not yet clicked.
            try await stage.interact(.dragArrowOverZoomedPicture) {
                try stage.send(.leftMouseDown, at: arrow)
                try stage.send(
                    .leftMouseDragged,
                    at: arrow.moved(by: Self.move)
                )
            }
            #expect(stage.shown == zoomed)
            try stage.send(.leftMouseUp, at: arrow.moved(by: Self.move))
        }
    }

    private func expect(_ shown: CGRect, at origin: CGPoint) {
        #expect(
            abs(shown.minX - origin.x) < 1 && abs(shown.minY - origin.y) < 1,
            "\(shown) is not at \(origin)"
        )
    }

    /// Opens the lightbox on the first of `count` pictures of `pixels`'
    /// shape and double-clicks its middle, which zooms it to twice its
    /// fitted size.
    private func withZoomedPicture(
        pixels: CGSize,
        count: Int = 1,
        _ body: (ZoomStage) async throws -> Void
    ) async throws {
        let answers = OwedAnswers()
        defer { answers.close() }
        let images = try imageStore(pixels: pixels, answers: answers)
        let items = pictures(count)
        var dismissals = 0
        let viewWork = ViewWorkCounter()
        let size = NSSize(width: 800, height: 600)
        try await SnapshotTestSupport.withHostedWindow(
            MacLightbox(
                place: LightboxPlace(
                    items: items,
                    current: items[0],
                    neighbors: count > 1
                        ? LightboxNeighbors(
                            previous: items[count - 1].id,
                            next: items[1].id
                        )
                        : nil
                ),
                load: LightboxImageLoad.withoutLiveText(),
                onSelect: { _ in },
                onDismiss: { dismissals += 1 }
            )
            .frame(width: size.width, height: size.height)
            .environment(images)
            .environment(BugReports.recording())
            .environment(\.viewWorkCounter, viewWork),
            size: size,
            fake: answers
        ) { window, host in
            let zoom = try #require(
                host.firstDescendant(ofType: ZoomScrollView.self)
            )
            let stage = ZoomStage(
                window: window,
                zoom: zoom,
                answers: answers,
                viewWork: viewWork,
                dismissals: { dismissals }
            )
            for click in 1...2 {
                try HostedInput.click(
                    at: stage.middle,
                    in: window,
                    count: click
                )
            }
            try await stage.settle()
            try #require(zoom.magnification == 2)
            try await body(stage)
        }
    }

    /// Pictures of `pixels`' shape, with tiles four times as fine.
    private func imageStore(pixels: CGSize, answers: OwedAnswers) throws
        -> ImageStore
    {
        // Few pixels past the stage's, so that a double-click zooms to twice
        // the fitted size.
        let level = BridgeTileLevel(
            width: UInt32(pixels.width * 4),
            height: UInt32(pixels.height * 4),
            columns: 1,
            rows: 1
        )
        let handle = FakeAppHandle(
            line: answers,
            pictureBytes: try PngFixture.bytes(
                width: Int(pixels.width),
                height: Int(pixels.height)
            ),
            tileLevels: BridgePictureTiles(tileEdge: 512, levels: [level])
        )
        return ImageStore(handle: handle, unanswered: answers.unanswered)
    }

    private func pictures(_ count: Int) -> [LightboxItem] {
        (1...count)
            .map { number in
                LightboxItem(
                    id: "\(number)",
                    label: "Picture \(number)",
                    image: .remote(
                        BridgeRemoteImageSet(
                            url: "https://images.example/\(number).png",
                            downscaled: []
                        )
                    )
                )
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
            bugReporter: RecordingBugReporter(),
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

/// The hosted lightbox and the view that zooms its picture.
@MainActor
private struct ZoomStage {
    let window: NSWindow
    let zoom: ZoomScrollView
    let answers: OwedAnswers
    let viewWork: ViewWorkCounter
    let dismissals: () -> Int

    /// The picture's place in the window.
    var shown: CGRect {
        zoom.picture.convert(zoom.picture.bounds, to: nil)
    }

    /// The middle of the view that zooms the picture, in the window.
    var middle: CGPoint {
        let box = zoom.convert(zoom.bounds, to: nil)
        return CGPoint(x: box.midX, y: box.midY)
    }

    func settle() async throws {
        try await Wait.untilSettled(window: window, fake: answers)
    }

    func send(_ type: NSEvent.EventType, at point: CGPoint) throws {
        try HostedInput.sendPointer(type, at: point, in: window)
    }

    /// Performs `interaction` with `input`, waits until the screen has
    /// settled, and checks that the views stayed within their work budgets
    /// and that core took no call.
    func interact(
        _ interaction: baeWorkBudgets.Interaction,
        _ input: () async throws -> Void
    ) async throws {
        try await settle()
        let calls = answers.calls.all.count
        try await CountedInteraction.run(
            "\(interaction)",
            counter: viewWork,
            settle: { try await settle() },
            body: {
                try await input()
                try await settle()
            }
        )
        WorkBudgets.expectWithin(interaction, counter: viewWork)
        #expect(Array(answers.calls.all.dropFirst(calls)) == [])
    }

    /// The middle of the forward arrow, the arrow further to the right, in
    /// the window.
    func forwardArrow() throws -> CGPoint {
        let tree = try AccessibilityTree.read(of: window, subject: "lightbox")
        let arrows = tree.nodes.filter {
            $0.role == NSAccessibility.Role.button.rawValue
                && $0.frame.width == 48 && $0.frame.height == 48
        }
        let forward = try #require(
            arrows.map { $0.center(in: window) }.max { $0.x < $1.x },
            "the lightbox lists no arrows"
        )
        return forward
    }
}

extension CGPoint {
    fileprivate func moved(by distance: CGSize) -> CGPoint {
        CGPoint(x: x + distance.width, y: y + distance.height)
    }
}
