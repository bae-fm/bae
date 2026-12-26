import BaeKit
import BaeKitServices
import CoreGraphics
import FakeCore
import Foundation
import Observation
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

struct PictureTilesTests {
    /// A 6000 by 4000 picture's levels, as core cuts them: halving from its
    /// own size until one tile holds it.
    private static let tiles = BridgePictureTiles(
        tileEdge: 512,
        levels: [
            level(6000, 4000),
            level(3000, 2000),
            level(1500, 1000),
            level(750, 500),
            level(375, 250),
        ]
    )

    private static func level(_ width: UInt32, _ height: UInt32)
        -> BridgeTileLevel
    {
        BridgeTileLevel(
            width: width,
            height: height,
            columns: (width + 511) / 512,
            rows: (height + 511) / 512
        )
    }

    /// The picture fitted to a stage 600 by 400 points large, over a copy
    /// decoded 1200 pixels wide.
    private let grid = PictureTileGrid(
        tiles: tiles,
        size: CGSize(width: 600, height: 400),
        copyPixels: 1200
    )

    @Test("A zoom draws the smallest level with a pixel for each one drawn")
    func levelMatchesTheScreensPixels() {
        // At rest on a Retina screen, 1200 pixels across: the 1500 level.
        #expect(grid.level(forScale: 2) == 2)
        // Zoomed in four times: 4800 pixels, which only the picture's own
        // size has.
        #expect(grid.level(forScale: 8) == 0)
        // Zoomed in twice: 2400 pixels, which the 3000 level covers.
        #expect(grid.level(forScale: 4) == 1)
        // Further in than the picture's own pixels go.
        #expect(grid.level(forScale: 64) == 0)
    }

    @Test("Only the levels finer than the fitted copy draw tiles")
    func levelsFinerThanTheCopy() {
        #expect(grid.drawnLevels == [2, 1, 0])
        let sharp = PictureTileGrid(
            tiles: Self.tiles,
            size: grid.size,
            copyPixels: 6000
        )
        #expect(sharp.drawnLevels == [])
    }

    @Test("A tile covers its share of the stage, the last ones cut short")
    func tileRects() {
        #expect(
            grid.rect(of: PictureTileKey(level: 0, x: 0, y: 0))
                == CGRect(x: 0, y: 0, width: 51.2, height: 51.2)
        )
        // The last column of the picture's own size holds 6000 - 11 × 512
        // = 368 pixels.
        let last = grid.rect(of: PictureTileKey(level: 0, x: 11, y: 7))
        #expect(abs(last.width - 36.8) < 0.001)
        #expect(abs(last.maxX - 600) < 0.001)
        #expect(abs(last.maxY - 400) < 0.001)
    }

    @Test("The tiles an area touches, and none beyond the picture")
    func keysInAnArea() {
        let keys = grid.keys(
            level: 0,
            in: CGRect(x: 50, y: 0, width: 60, height: 10)
        )
        #expect(
            keys == [0, 1, 2].map { PictureTileKey(level: 0, x: $0, y: 0) }
        )
        let edge = grid.keys(
            level: 4,
            in: CGRect(x: -100, y: -100, width: 1000, height: 1000)
        )
        #expect(edge == [PictureTileKey(level: 4, x: 0, y: 0)])
        #expect(
            grid.keys(level: 0, in: CGRect(x: 700, y: 0, width: 10, height: 10))
                .isEmpty
        )
    }

    @Test("A tile that leaves the screen stops its read, and closing stops all")
    @MainActor
    func leavingTilesStopTheirReads() async throws {
        let reads = TileReads()
        let images = ImageStore(fetchPictureTile: { _, level, x, y in
            reads.started(
                PictureTileKey(level: Int(level), x: Int(x), y: Int(y))
            )
            do {
                try await Task.neverAnswers()
            }
            catch {
                reads.stopped(
                    PictureTileKey(level: Int(level), x: Int(x), y: Int(y))
                )
                throw error
            }
        })
        let source = PictureTileSource(
            picture: .remote(
                image: BridgeRemoteImageSet(
                    url: "https://images.example/front.png",
                    downscaled: []
                )
            ),
            images: images,
            bugReporter: BugReports(RecordingBugReporter()),
            levelsArrived: { _ in },
            tileArrived: { _ in },
            failed: { _ in }
        )
        let kept = PictureTileKey(level: 0, x: 0, y: 0)
        let left = PictureTileKey(level: 0, x: 1, y: 0)
        source.request(kept)
        source.request(left)
        try await Wait.until { reads.started.count == 2 }

        source.keepOnly([kept])
        try await Wait.until { reads.stopped == [left] }

        source.close()
        try await Wait.until { reads.stopped == [left, kept] }
    }

    @Test("An arrived tile is drawn from memory and not asked for again")
    @MainActor
    func arrivedTilesAreKept() async throws {
        let png = try PngFixture.bytes(width: 512, height: 512)
        let reads = TileReads()
        let images = ImageStore(fetchPictureTile: { _, level, x, y in
            reads.started(
                PictureTileKey(level: Int(level), x: Int(x), y: Int(y))
            )
            return png
        })
        let arrived = ArrivedTiles()
        let source = PictureTileSource(
            picture: .remote(
                image: BridgeRemoteImageSet(
                    url: "https://images.example/front.png",
                    downscaled: []
                )
            ),
            images: images,
            bugReporter: BugReports(RecordingBugReporter()),
            levelsArrived: { _ in },
            tileArrived: { arrived.keys.append($0) },
            failed: { _ in }
        )
        let key = PictureTileKey(level: 2, x: 1, y: 1)
        source.request(key)
        try await Wait.until { arrived.keys == [key] }
        #expect(source.tile(key)?.width == 512)

        source.request(key)
        source.keepOnly([key])
        #expect(reads.started == [key])
    }

    @Test("A tile on screen stays drawn when memory keeps no tile off screen")
    @MainActor
    func tilesOnScreenOutlastMemoryPressure() async throws {
        let png = try PngFixture.bytes(width: 512, height: 512)
        let reads = TileReads()
        let images = ImageStore(fetchPictureTile: { _, level, x, y in
            reads.started(
                PictureTileKey(level: Int(level), x: Int(x), y: Int(y))
            )
            return png
        })
        let arrived = ArrivedTiles()
        // Memory pressure empties the cache of tiles off screen, as a budget
        // smaller than one tile does.
        let source = PictureTileSource(
            picture: .remote(
                image: BridgeRemoteImageSet(
                    url: "https://images.example/front.png",
                    downscaled: []
                )
            ),
            images: images,
            bugReporter: BugReports(RecordingBugReporter()),
            levelsArrived: { _ in },
            tileArrived: { arrived.keys.append($0) },
            failed: { _ in },
            offScreenBytes: 1
        )
        let shown = PictureTileKey(level: 2, x: 1, y: 1)
        let left = PictureTileKey(level: 2, x: 2, y: 1)
        source.request(shown)
        source.request(left)
        try await Wait.until { Set(arrived.keys) == [shown, left] }

        source.keepOnly([shown])
        #expect(source.tile(shown)?.width == 512)
        #expect(source.tile(left) == nil)
        source.request(shown)
        #expect(reads.started.filter { $0 == shown } == [shown])
    }

    @Test(
        "The app is unsettled from a zoom's ask until its tile is drawn, except while the fake owes an answer"
    )
    @MainActor
    func readsKeepTheAppUnsettled() async throws {
        let line = OwedAnswers()
        let png = try PngFixture.bytes(width: 512, height: 512)
        // Each read waits at its gate, on its way to the fake.
        let levelsGate = FetchGate()
        let tileGate = FetchGate()
        let images = ImageStore(
            fetchPictureTiles: { _ in
                await levelsGate.pass()
                return try await line.call("pictureTiles") { Self.tiles }
            },
            fetchPictureTile: { _, _, _, _ in
                await tileGate.pass()
                return try await line.call("pictureTile") { png }
            },
            unanswered: line.unanswered
        )
        @MainActor
        func pendingWork() -> String? {
            FakeSettling.pendingWork(line: line, windowWork: nil)
        }
        let arrived = ArrivedTiles()
        let source = PictureTileSource(
            picture: .remote(
                image: BridgeRemoteImageSet(
                    url: "https://images.example/front.png",
                    downscaled: []
                )
            ),
            images: images,
            bugReporter: BugReports(RecordingBugReporter()),
            levelsArrived: { _ in arrived.pendingWork.append(pendingWork()) },
            tileArrived: {
                arrived.pendingWork.append(pendingWork())
                arrived.keys.append($0)
            },
            failed: { _ in }
        )

        source.readLevels()
        #expect(pendingWork() != nil)
        await levelsGate.open()
        try await Wait.until { line.owed == 1 && pendingWork() == nil }
        #expect(line.handOnNext())
        try await Wait.until { pendingWork() == nil }
        #expect(arrived.pendingWork.count == 1)

        let key = PictureTileKey(level: 0, x: 0, y: 0)
        source.request(key)
        #expect(pendingWork() != nil)
        await tileGate.open()
        try await Wait.until { line.owed == 1 && pendingWork() == nil }
        #expect(line.handOnNext())
        try await Wait.until { pendingWork() == nil }
        #expect(arrived.keys == [key])
        #expect(arrived.pendingWork.allSatisfy { $0 != nil })
    }
}

extension PictureTilesTests {
    @Test(
        "A double-tap goes to the picture's own pixels when they reach past twice its fitted size"
    )
    func doubleTapGoesToThePicturesPixels() {
        // 6000 pixels over 600 points on a Retina screen, 1200 pixels across.
        #expect(grid.doubleTapZoom(backingScale: 2) == 5)
    }

    @Test(
        "A double-tap goes to twice the fitted size when the picture's own pixels reach less"
    )
    func doubleTapGoesToTwiceTheFit() {
        // Fitted 2000 points wide on a Retina screen, the 6000 pixels reach
        // one and a half times the fitted size.
        let wide = PictureTileGrid(
            tiles: Self.tiles,
            size: CGSize(width: 2000, height: 1333),
            copyPixels: 4000
        )
        #expect(wide.doubleTapZoom(backingScale: 2) == 2)
    }

    @Test("A pinch stops at twice the picture's own pixels")
    func pinchStopsAtTwiceThePicturesPixels() {
        #expect(grid.maxZoom(backingScale: 2) == 10)
    }

    @Test(
        "A pinch stops at twice the fitted size when the picture's own pixels reach less than the fit"
    )
    func pinchStopsAtTwiceTheFit() {
        // Fitted 4000 points wide on a Retina screen, the 6000 pixels reach
        // three quarters of the fitted size.
        let wide = PictureTileGrid(
            tiles: Self.tiles,
            size: CGSize(width: 4000, height: 2667),
            copyPixels: 8000
        )
        #expect(wide.maxZoom(backingScale: 2) == 2)
    }
}

final class TileReads: Sendable {
    private let asks = Counter()
    private let startedLog = CallLog<PictureTileKey>()
    private let stoppedLog = CallLog<PictureTileKey>()

    var asked: Int { asks.count }
    var started: [PictureTileKey] { startedLog.all }
    var stopped: [PictureTileKey] { stoppedLog.all }

    /// The number of this ask of the levels, counted from 1.
    func ask() -> Int { asks.increment() }

    func started(_ key: PictureTileKey) { startedLog.record(key) }

    func stopped(_ key: PictureTileKey) { stoppedLog.record(key) }
}

@MainActor
@Observable
private final class ArrivedTiles {
    var keys: [PictureTileKey] = []
    /// What kept the app unsettled as the levels and each tile arrived.
    var pendingWork: [String?] = []
}
