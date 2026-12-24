import BaeKit
import CoreGraphics
import Foundation
import OSLog

private let logger = Logger.bae("PictureTiles")

/// One tile of a picture: column `x` and row `y` of level `level`, 0 being
/// the picture's own size.
public struct PictureTileKey: Hashable, Sendable {
    public let level: Int
    public let x: Int
    public let y: Int

    public init(level: Int, x: Int, y: Int) {
        self.level = level
        self.x = x
        self.y = y
    }
}

/// Where a picture's tiles fall on a view that shows the whole picture
/// `size` points large, before any zoom, over the copy fitted to it,
/// `copyPixels` wide.
public struct PictureTileGrid: Equatable {
    public let tiles: BridgePictureTiles
    public let size: CGSize
    public let copyPixels: Int

    /// The least zoom a double-tap or double-click goes to, twice the fitted
    /// size, and the zoom it goes to before the picture's size is known.
    public static let leastDoubleTapZoom: CGFloat = 2

    public init(tiles: BridgePictureTiles, size: CGSize, copyPixels: Int) {
        self.tiles = tiles
        self.size = size
        self.copyPixels = copyPixels
    }

    /// The zoom at which one pixel of the picture covers one pixel of a
    /// screen that draws `backingScale` pixels for each point.
    public func ownPixelZoom(backingScale: CGFloat) -> CGFloat {
        CGFloat(tiles.levels[0].width) / (size.width * backingScale)
    }

    /// The zoom a double-tap or double-click goes to: to the picture's own
    /// pixels, or to twice the fitted size when that is more.
    public func doubleTapZoom(backingScale: CGFloat) -> CGFloat {
        max(Self.leastDoubleTapZoom, ownPixelZoom(backingScale: backingScale))
    }

    /// The zoom a pinch stops at: twice the picture's own pixels, or twice
    /// the fitted size when that is more.
    public func maxZoom(backingScale: CGFloat) -> CGFloat {
        max(2, ownPixelZoom(backingScale: backingScale) * 2)
    }

    /// The level a view draws at `scale` pixels per point: the smallest one
    /// with a pixel for each pixel drawn, or the picture's own size when
    /// none has.
    public func level(forScale scale: CGFloat) -> Int {
        let needed = size.width * scale
        var chosen = 0
        for (index, level) in tiles.levels.enumerated()
        where CGFloat(level.width) >= needed.rounded(.down) {
            chosen = index
        }
        return chosen
    }

    /// The levels finer than the fitted copy, coarsest first: the ones whose
    /// tiles show more than the copy does.
    public var drawnLevels: [Int] {
        tiles.levels.indices.reversed()
            .filter {
                Int(tiles.levels[$0].width) > copyPixels
            }
    }

    /// The area `key` covers, in the view's points.
    public func rect(of key: PictureTileKey) -> CGRect {
        let level = tiles.levels[key.level]
        let edge = Int(tiles.tileEdge)
        let left = key.x * edge
        let top = key.y * edge
        let width = min(edge, Int(level.width) - left)
        let height = min(edge, Int(level.height) - top)
        let across = size.width / CGFloat(level.width)
        let down = size.height / CGFloat(level.height)
        return CGRect(
            x: CGFloat(left) * across,
            y: CGFloat(top) * down,
            width: CGFloat(width) * across,
            height: CGFloat(height) * down
        )
    }

    /// The tiles of `level` that `rect`, in the view's points, touches.
    public func keys(level index: Int, in rect: CGRect) -> [PictureTileKey] {
        let level = tiles.levels[index]
        let area = rect.intersection(CGRect(origin: .zero, size: size))
        guard !area.isNull, !area.isEmpty else { return [] }
        let edge = CGFloat(tiles.tileEdge)
        let across = CGFloat(level.width) / size.width / edge
        let down = CGFloat(level.height) / size.height / edge
        let columns = Int(level.columns) - 1
        let rows = Int(level.rows) - 1
        let first = (
            x: min(columns, Int((area.minX * across).rounded(.down))),
            y: min(rows, Int((area.minY * down).rounded(.down)))
        )
        let last = (
            x: min(columns, Int((area.maxX * across).rounded(.up)) - 1),
            y: min(rows, Int((area.maxY * down).rounded(.up)) - 1)
        )
        guard first.x <= last.x, first.y <= last.y else { return [] }
        return (first.y...last.y)
            .flatMap { y in
                (first.x...last.x)
                    .map { x in
                        PictureTileKey(level: index, x: x, y: y)
                    }
            }
    }
}

/// The tiles of one picture a viewer zooms: core's levels once a zoom asks
/// for them, and the decoded tiles the viewer draws, fetched as they come on
/// screen. It holds the tiles the viewer shows and those that arrived since
/// the viewer last moved, so a tile on screen draws once it arrived, and a
/// cache that memory pressure may empty keeps a few screens' worth of the
/// tiles that left the screen. Drawing threads read it, so a lock guards its
/// state.
///
/// Each read keeps an ask of the image store (`ImageAsk`) from its request
/// until the viewer has the answer, so that a test's settle waits for it.
public final class PictureTileSource: @unchecked Sendable {
    /// What the decoded tiles off screen take in memory at most: about four
    /// screens of a large display.
    @usableFromInline
    static let offScreenByteBudget = 64 * 1024 * 1024

    /// One read of a tile, which only the read that still holds its place in
    /// `reads` may change state for.
    private final class TileRead: @unchecked Sendable {
        var task: Task<Void, Never>?
    }

    private let picture: BridgeCoverImageSource
    private let images: ImageStore
    private let bugReporter: any BridgeBugReporter
    /// Runs on the main actor when the levels arrive.
    private let levelsArrived: @MainActor @Sendable (BridgePictureTiles) -> Void
    /// Runs on the main actor when a tile arrives.
    private let tileArrived: @MainActor @Sendable (PictureTileKey) -> Void
    /// Runs on the main actor when core could not give the levels or a tile.
    private let failed:
        @MainActor @Sendable (_ failure: LightboxFailure) -> Void

    private let lock = NSLock()
    private var levels: BridgePictureTiles?
    public private(set) var levelsRead: Task<Void, Never>?
    private var reads: [PictureTileKey: TileRead] = [:]
    /// The tiles the viewer shows and those that arrived since it last moved.
    private var held: [PictureTileKey: CGImage] = [:]
    /// Whether the picture's levels or a tile failed, which the viewer shows
    /// and asks again by making a source of its own.
    private var hasFailed = false
    private let decoded = NSCache<NSString, CGImage>()

    public init(
        picture: BridgeCoverImageSource,
        images: ImageStore,
        bugReporter: any BridgeBugReporter,
        levelsArrived:
            @escaping @MainActor @Sendable (BridgePictureTiles) ->
            Void,
        tileArrived: @escaping @MainActor @Sendable (PictureTileKey) -> Void,
        failed:
            @escaping @MainActor @Sendable (_ failure: LightboxFailure) -> Void,
        offScreenBytes: Int = offScreenByteBudget
    ) {
        self.picture = picture
        self.images = images
        self.bugReporter = bugReporter
        self.levelsArrived = levelsArrived
        self.tileArrived = tileArrived
        self.failed = failed
        decoded.totalCostLimit = offScreenBytes
    }

    /// Whether tiles are on their way.
    public var isReading: Bool {
        lock.withLock { levelsRead != nil || !reads.isEmpty }
    }

    /// Ask core for the picture's levels, which cuts its tiles the first
    /// time: once, and not again after a failure.
    public func readLevels() {
        lock.withLock {
            guard levels == nil, levelsRead == nil, !hasFailed else { return }
            let ask = images.ask()
            levelsRead = Task { [self] in
                defer { withExtendedLifetime(ask) {} }
                do {
                    let tiles = try await images.pictureTiles(picture)
                    // The bridge call does not throw on a cancel, so a viewer
                    // that closed meanwhile is told here.
                    try Task.checkCancellation()
                    lock.withLock {
                        levels = tiles
                        levelsRead = nil
                    }
                    await levelsArrived(tiles)
                }
                catch is CancellationError {
                    return
                }
                catch {
                    // A viewer that closed meanwhile has nothing to say.
                    guard !Task.isCancelled else { return }
                    lock.withLock { levelsRead = nil }
                    await fail(error)
                }
            }
        }
    }

    /// The tile `key`, once it arrived, while the viewer shows it or memory
    /// keeps it.
    public func tile(_ key: PictureTileKey) -> CGImage? {
        lock.withLock { held[key] } ?? decoded.object(forKey: Self.name(key))
    }

    /// Fetch the tile `key` unless it is here or on its way, or a failure
    /// stopped the reads.
    public func request(_ key: PictureTileKey) {
        if tile(key) != nil { return }
        lock.withLock {
            guard reads[key] == nil, !hasFailed else { return }
            let read = TileRead()
            reads[key] = read
            let ask = images.ask()
            read.task = Task { [self] in
                defer { withExtendedLifetime(ask) {} }
                await self.read(key, as: read)
            }
        }
    }

    /// Keep fetching and holding only the tiles in `wanted`, and fetch those
    /// of them that are missing: the viewer moved, so the rest no longer
    /// show, and their tiles go to the cache memory pressure may empty.
    public func keepOnly(_ wanted: Set<PictureTileKey>) {
        lock.withLock {
            for (key, read) in reads where !wanted.contains(key) {
                read.task?.cancel()
                reads.removeValue(forKey: key)
            }
            for (key, tile) in held where !wanted.contains(key) {
                held.removeValue(forKey: key)
                decoded.setObject(
                    tile,
                    forKey: Self.name(key),
                    cost: Self.cost(of: tile)
                )
            }
            for key in wanted where held[key] == nil {
                if let tile = decoded.object(forKey: Self.name(key)) {
                    held[key] = tile
                }
            }
        }
        for key in wanted {
            request(key)
        }
    }

    /// The viewer closed: stop every read, which stops core's cut when no
    /// other viewer wants the picture.
    public func close() {
        lock.withLock {
            levelsRead?.cancel()
            levelsRead = nil
            for read in reads.values {
                read.task?.cancel()
            }
            reads.removeAll()
            held.removeAll()
        }
    }

    private func read(_ key: PictureTileKey, as read: TileRead) async {
        do {
            let tile = try await images.pictureTile(
                picture,
                level: UInt32(key.level),
                x: UInt32(key.x),
                y: UInt32(key.y)
            )
            try Task.checkCancellation()
            lock.withLock {
                // A read the viewer stopped as the tile arrived fetched a
                // tile off screen.
                if reads[key] === read {
                    held[key] = tile
                }
                else {
                    decoded.setObject(
                        tile,
                        forKey: Self.name(key),
                        cost: Self.cost(of: tile)
                    )
                }
                endRead(of: key, read)
            }
            await tileArrived(key)
        }
        catch is CancellationError {
            return
        }
        catch {
            // A read that was cancelled meanwhile has nothing to say, and
            // its place may be a newer read's.
            guard !Task.isCancelled else { return }
            lock.withLock { endRead(of: key, read) }
            await fail(error)
        }
    }

    /// Take `read` out of `reads` when it still holds `key`'s place. Called
    /// under the lock.
    private func endRead(of key: PictureTileKey, _ read: TileRead) {
        if reads[key] === read {
            reads.removeValue(forKey: key)
        }
    }

    /// Stop asking and tell the viewer, once. An error that is not core's
    /// own is a bug, which goes to the bug report too.
    private func fail(_ error: any Error) async {
        let first = lock.withLock {
            let first = !hasFailed
            hasFailed = true
            return first
        }
        guard first else { return }
        logger.warning(
            "No tiles of \(String(describing: self.picture)): \(String(reflecting: error))"
        )
        await failed(
            LightboxFailure(
                of: error,
                operation: "zoom a picture",
                bugReporter: bugReporter
            )
        )
    }

    /// What a decoded tile takes in memory.
    private static func cost(of tile: CGImage) -> Int {
        tile.width * tile.height * 4
    }

    private static func name(_ key: PictureTileKey) -> NSString {
        "\(key.level)/\(key.x)_\(key.y)" as NSString
    }
}

extension PictureTileSource {
    /// Draw the tiles of `grid` that `rect` touches at `scale` pixels per
    /// point into `context`, whose space is the view's points from the top
    /// left: the coarser levels' tiles first, so a tile still on its way
    /// shows the best one here, and those of the level `scale` needs last.
    /// Asks for that level's missing tiles when `requesting`. Draws nothing
    /// where the fitted copy shows as much.
    public func draw(
        _ grid: PictureTileGrid,
        in context: CGContext,
        rect: CGRect,
        scale: CGFloat,
        requesting: Bool
    ) {
        let wanted = grid.level(forScale: scale)
        for level in grid.drawnLevels where level >= wanted {
            for key in grid.keys(level: level, in: rect) {
                if let tile = tile(key) {
                    drawUpright(tile, in: grid.rect(of: key), context: context)
                }
                else if requesting, level == wanted {
                    request(key)
                }
            }
        }
    }
}

/// Draw `image` upright into `rect` of `context`, whose space runs down from
/// the top left.
public func drawUpright(_ image: CGImage, in rect: CGRect, context: CGContext) {
    context.saveGState()
    context.translateBy(x: 0, y: rect.minY + rect.maxY)
    context.scaleBy(x: 1, y: -1)
    context.interpolationQuality = .high
    context.draw(image, in: rect)
    context.restoreGState()
}
