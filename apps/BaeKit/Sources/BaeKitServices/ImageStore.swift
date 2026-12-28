import BaeKit
import BaeKitStore
import CoreGraphics
import Foundation
import Observation
import os.log

#if canImport(AppKit)
    import AppKit
#elseif canImport(UIKit)
    import UIKit
#endif

private let logger = Logger.bae("ImageStore")

/// What an image slot shows, and therefore where its bytes come from. Every
/// image in the app is one of these; a view names the content and renders
/// whatever `ImageStore` hands back. Each names the identity its bytes have, so
/// its decodes are cached under it.
public enum ImageContent: Equatable, Hashable, Sendable {
    /// A curated library image — a release cover or an artist portrait — read
    /// by its versioned reference.
    case libraryImage(BridgeImageRef)
    /// One slot of a release's image strip: its cover, or one of the release's
    /// own image files. Core dispatches the read on the `BridgeGallerySource`,
    /// so the UI never picks the byte source itself.
    case releaseImage(releaseId: String, source: BridgeGallerySource)
    /// Provider art (Cover Art Archive, Discogs) that isn't in the library:
    /// the original and every downscaled copy its catalog serves. Fetched
    /// through core, which owns every socket the app opens and reads the copy
    /// the slot's pixel size needs — no view names a thumbnail, so none can
    /// draw one too small for it.
    case remote(BridgeRemoteImageSet)
    /// A file on disk the user is previewing before it enters the library — an
    /// import candidate's cover or folder image — at the version core's scan
    /// read. A file replaced at the same path is a new version, so it is new
    /// content; nothing here reads the file to find that out, and core reads
    /// it for every decode.
    case localFile(BridgeFileVersion)
    /// A picture embedded in the tags of a candidate's audio files, as core
    /// stored it in the candidate's tag snapshot, named by the hash of its
    /// bytes — the identity of these bytes. A list row names the picture and
    /// carries none of it: the bytes are fetched, by candidate and hash, when
    /// a slot draws it.
    case embeddedCover(candidateKey: Data, hash: String)
    /// A person's avatar, at the version their profile names: a new picture
    /// is a new version, so it is new content.
    case avatar(person: String, version: String)
    /// The cover of an album the library lacks, at the address its catalog
    /// serves it from: core fetches it once and keeps it in the library.
    case catalogCover(url: String)

    /// The render content for a cover the import flow draws: a candidate file
    /// on disk, artwork its tags carry, provider art at a URL, or the cover of
    /// the library release imported from the folder.
    public init(bridge: BridgeCoverImageSource) {
        switch bridge {
        case .library(let image):
            self = .libraryImage(image)
        case .releaseImage(let releaseId, let source):
            self = .releaseImage(releaseId: releaseId, source: source)
        case .local(let file):
            self = .localFile(file)
        case .remote(let image):
            self = .remote(image)
        case .embedded(let candidateKey, let hash):
            self = .embeddedCover(candidateKey: candidateKey, hash: hash)
        }
    }

    /// The picture the viewer zooms, as core names it for its tiles; nil for
    /// an artist's image or an avatar, which no viewer zooms.
    public var tiledSource: BridgeCoverImageSource? {
        switch self {
        case .libraryImage(let image):
            image.imageType == .cover ? .library(image: image) : nil
        case .releaseImage(let releaseId, let source):
            .releaseImage(releaseId: releaseId, source: source)
        case .remote(let image):
            .remote(image: image)
        case .localFile(let file):
            .local(file: file)
        case .embeddedCover(let candidateKey, let hash):
            .embedded(candidateKey: candidateKey, hash: hash)
        case .avatar, .catalogCover:
            nil
        }
    }

    /// Human-readable description for failure logs.
    public var description: String {
        switch self {
        case .libraryImage(let image):
            return "library image: \(image.imageType) \(image.id)"
        case .releaseImage(let releaseId, _):
            return "release image: \(releaseId)"
        case .remote(let image):
            return "remote image: \(image.url)"
        case .localFile(let file):
            return "image at path: \(file.url.path)"
        case .embeddedCover(_, let hash):
            return "embedded picture: \(hash)"
        case .avatar(let person, _):
            return "avatar of: \(person)"
        case .catalogCover(let url):
            return "catalog cover: \(url)"
        }
    }
}

/// The app's image pipeline: bytes → decode at the slot's pixel size on the
/// decode queue → one bounded decoded cache → synchronous first-frame read. One instance per running
/// library, read from the SwiftUI environment; views hold no fetch, cache, or
/// decode logic of their own.
///
/// A decode is keyed by the content reference the caller supplied, its pixel
/// size and its slot's fit. Content at one library, release, or remote reference is stable for the
/// lifetime of an image in bae; a workflow that replaces it supplies a new
/// reference. A local file's reference is the version core's scan read — its
/// path, size, and modification time — so a file replaced at the same path
/// arrives as a new reference once core rescans it, and the store never reads
/// a file to decide what it holds.
public final class ImageStore: Sendable, Observable {
    /// Bytes of a curated library image for `slot`, or nil when no such image
    /// exists. Core picks the cover's browse or large copy.
    private let fetchLibraryImageBytes:
        @Sendable (_ image: BridgeImageRef, _ slot: BridgePictureSlot)
            async throws -> Data?
    /// Bytes of one of a release's image-strip slots for `slot`: a cover's
    /// copy, or a release image's preview.
    private let fetchReleaseImageBytes:
        @Sendable (
            _ releaseId: String,
            _ source: BridgeGallerySource,
            _ slot: BridgePictureSlot
        ) async throws -> Data
    /// Bytes of provider art for `slot`, or nil when the source serves no
    /// image there — cover addresses are derived from a release's ids, so an
    /// offered one can hold nothing. Core picks the copy.
    private let fetchRemoteImage:
        @Sendable (_ image: BridgeRemoteImageSet, _ slot: BridgePictureSlot)
            async throws -> Data?
    /// Bytes of one of an import candidate's pictures for `slot`: a copy core
    /// made at the step that covers it. Core reads the file, once and off the
    /// app's threads, and stops when the call is cancelled and no other call
    /// wants the picture.
    private let fetchPicture:
        @Sendable (
            _ source: BridgeCoverImageSource,
            _ slot: BridgePictureSlot,
            _ turn: BridgePictureTurnSignal
        ) async throws -> Data
    /// Bytes of a person's avatar, or nil when they have none.
    private let fetchAvatarBytes:
        @Sendable (_ person: String) async throws -> Data?
    /// Bytes of the cover a catalog serves at an address for an album the
    /// library lacks, or nil when the address serves no image. Core keeps it.
    private let fetchCatalogCover:
        @Sendable (_ url: String) async throws -> Data?
    /// The levels of a picture's tiles. Core cuts the picture into tiles
    /// the first time, and stops the cut when the call is cancelled and no
    /// other call wants the picture.
    private let fetchPictureTiles:
        @Sendable (_ source: BridgeCoverImageSource) async throws ->
            BridgePictureTiles
    /// The bytes of one tile: column `x` and row `y` of level `level`.
    private let fetchPictureTile:
        @Sendable (
            _ source: BridgeCoverImageSource,
            _ level: UInt32,
            _ x: UInt32,
            _ y: UInt32
        ) async throws -> Data

    private let cache: DecodedImageCache
    private let decodeQueue: ImageDecodeQueue
    private let inFlightLoads = InFlightImageLoads()

    /// What the decoded cache holds at most, in decoded bytes, for every kind
    /// of content together.
    private static let decodedByteBudget = 256 * 1024 * 1024

    #if DEBUG
        /// Posted after each image enters the decoded cache, for a test to
        /// wait on.
        public static let didStoreImage = DecodedImageCache.didStore

        let asked: UnansweredCount
        let unanswered: UnansweredCount?

        /// How many images an `ImageAsk` asked for and has not yet handed
        /// back, decoded or failed, for a screenshot that waits until the art
        /// it shows is there. Read under observation tracking.
        public var unansweredImages: Int { asked.value }
    #endif

    public init(
        fetchLibraryImageBytes:
            @escaping @Sendable (BridgeImageRef, BridgePictureSlot) async throws
            -> Data? =
            { _, _ in nil },
        fetchReleaseImageBytes:
            @escaping @Sendable (String, BridgeGallerySource, BridgePictureSlot)
            async throws -> Data = { _, _, _ in
                throw ImageStoreUnavailable()
            },
        fetchRemoteImage:
            @escaping @Sendable (BridgeRemoteImageSet, BridgePictureSlot)
            async throws -> Data? = { _, _ in throw ImageStoreUnavailable() },
        fetchPicture:
            @escaping @Sendable (
                BridgeCoverImageSource,
                BridgePictureSlot,
                BridgePictureTurnSignal
            ) async throws -> Data = { _, _, _ in
                throw ImageStoreUnavailable()
            },
        fetchAvatarBytes:
            @escaping @Sendable (String) async throws -> Data? = { _ in nil },
        fetchCatalogCover:
            @escaping @Sendable (String) async throws -> Data? = { _ in
                throw ImageStoreUnavailable()
            },
        fetchPictureTiles:
            @escaping @Sendable (BridgeCoverImageSource) async throws ->
            BridgePictureTiles = { _ in throw ImageStoreUnavailable() },
        fetchPictureTile:
            @escaping @Sendable (
                BridgeCoverImageSource,
                UInt32,
                UInt32,
                UInt32
            ) async throws -> Data = { _, _, _, _ in
                throw ImageStoreUnavailable()
            },
        decodeQueue: ImageDecodeQueue = ImageDecodeQueue(),
        unanswered: UnansweredCount? = nil
    ) {
        self.fetchLibraryImageBytes = fetchLibraryImageBytes
        self.fetchReleaseImageBytes = fetchReleaseImageBytes
        self.fetchRemoteImage = fetchRemoteImage
        self.fetchPicture = fetchPicture
        self.fetchAvatarBytes = fetchAvatarBytes
        self.fetchCatalogCover = fetchCatalogCover
        self.fetchPictureTiles = fetchPictureTiles
        self.fetchPictureTile = fetchPictureTile
        cache = DecodedImageCache(totalCostLimit: Self.decodedByteBudget)
        self.decodeQueue = decodeQueue
        #if DEBUG
            self.unanswered = unanswered
            asked = UnansweredCount(includesInProcessTotal: unanswered == nil)
        #endif
    }

    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount? = nil
    ) {
        self.init(
            fetchLibraryImageBytes: {
                try await handle.fetchLibraryImageBytes(
                    image: $0,
                    slot: $1
                )
            },
            fetchReleaseImageBytes: {
                try await handle.fetchReleaseImageBytes(
                    releaseId: $0,
                    source: $1,
                    slot: $2
                )
            },
            fetchRemoteImage: Self.remoteImages(handle),
            fetchPicture: Self.pictures(handle),
            fetchAvatarBytes: {
                try await handle.settings().avatar(member: $0).map { Data($0) }
            },
            fetchCatalogCover: {
                try await handle.people().fetchCatalogCoverBytes(url: $0)
            },
            fetchPictureTiles: {
                try await handle.pictureTiles(source: $0)
            },
            fetchPictureTile: {
                Data(
                    try await handle.pictureTile(
                        source: $0,
                        level: $1,
                        x: $2,
                        y: $3
                    )
                )
            },
            unanswered: unanswered
        )
    }

    #if DEBUG
        // periphery:ignore
        /// All-no-op instance for shots. Resolves no bytes; shots
        /// don't have a live library to read from.
        public static func stub() -> ImageStore { ImageStore() }
    #endif

    /// The already-decoded image for `content` in `slot`, or nil when it
    /// isn't cached. Synchronous, so a view can draw the real art on its very
    /// first frame after (re)mounting — an async load that lands mid-animation
    /// inserts the image leaf with no prior position, which snaps it to its
    /// final place while everything around it is still animating.
    ///
    /// A memory-only lookup: it reads no file.
    public func cachedImage(
        _ content: ImageContent,
        slot: ImageSlot
    ) -> DecodedImage? {
        cache.image(for: cacheKey(content, slot: slot))
    }
}

extension ImageStore {
    /// Decoded image for `content` in `slot`: the cached decode when there is
    /// one, otherwise fetch the bytes, decode them on the decode queue at the
    /// slot's size in pixels, and store the result. Requests for the same
    /// content, size and fit share one load, including a decode that is already
    /// running after every earlier request for it was cancelled. The load
    /// reads and decodes in the highest turn any of its requests asks, and
    /// `turn` may change while this one waits. Returns nil when no
    /// such image exists (a library image with no bytes); a fetch or decode
    /// failure surfaces, not masked.
    nonisolated(nonsending) public func image(
        _ content: ImageContent,
        slot: ImageSlot,
        turn: ImageTurn = ImageTurn()
    ) async throws -> DecodedImage? {
        try await imageResult(
            content,
            slot: slot,
            turn: turn,
            present: nil
        )
        .get()
    }

    /// Give a visible slot its load's result on the main actor. Slots sharing
    /// a load receive its result together so they can update in one layout.
    /// `ask` is the slot's ask, which the load's request counts through
    /// (`ask()`); without one, the request makes its own.
    nonisolated(nonsending) public func presentImage(
        _ content: ImageContent,
        slot: ImageSlot,
        turn: ImageTurn = ImageTurn(),
        ask: ImageAsk? = nil,
        _ present:
            @escaping @MainActor @Sendable (Result<DecodedImage?, any Error>) ->
            Void
    ) async {
        _ = await imageResult(
            content,
            slot: slot,
            turn: turn,
            present: present,
            ask: ask
        )
    }

    // Stay on the caller's actor until the store counts the request. A
    // view gives up its scheduled read as it calls us, so a hop before
    // registration would let the window report idle between the two.
    // A request counts through its slot's ask (`ImageAsk`), else through
    // one of its own.
    nonisolated(nonsending) func imageResult(
        _ content: ImageContent,
        slot: ImageSlot,
        turn: ImageTurn,
        present: ImagePresentation?,
        ask: ImageAsk? = nil
    ) async -> ImageResult {
        let ask = ask ?? self.ask()
        defer { withExtendedLifetime(ask) {} }
        let key = cacheKey(
            content,
            slot: slot
        )
        if let cached = cache.image(for: key) {
            let result = ImageResult.success(cached)
            if let present {
                await MainActor.run {
                    guard !Task.isCancelled else { return }
                    present(result)
                }
            }
            return result
        }

        let waiter = InFlightImageWaiter(key: key)
        return await withTaskCancellationHandler {
            let request = inFlightLoads.join(
                waiter,
                asking: turn,
                present: present
            ) {
                [self] control, loadTurn in
                if let cached = cache.image(for: key) {
                    return cached
                }
                return try await loadImage(
                    content,
                    slot: slot,
                    turn: loadTurn,
                    control: control
                )
            }
            guard let request else { return .failure(CancellationError()) }
            // Slots share one answer from the fake. The first request waits
            // for the task through decode and delivery, even if its slot
            // disappears while another still wants the image.
            if !request.started { ask.joinedARunningLoad() }
            let result = await request.load.task.value
            inFlightLoads.finish(waiter)
            return result
        } onCancel: {
            inFlightLoads.leave(waiter)
        }
    }

    private func loadImage(
        _ content: ImageContent,
        slot: ImageSlot,
        turn: LoadTurn,
        control: LoadControl
    ) async throws -> DecodedImage? {
        guard
            let data = try await decodeSource(
                for: content,
                slot: slot.coreSlot,
                turn: turn.signal
            )
        else {
            return nil
        }
        let image = try await ImageLoader.load(
            data: data,
            slot: slot,
            queue: decodeQueue,
            admission: DecodeAdmission(
                turn: { turn.current },
                shouldStart: { control.beginDecoding() }
            )
        )
        cache.store(image, for: cacheKey(content, slot: slot))
        return image
    }

    /// The levels of the tiles a viewer zooms `source` from, 0 being the
    /// picture's own size.
    public func pictureTiles(
        _ source: BridgeCoverImageSource
    ) async throws -> BridgePictureTiles {
        try await fetchPictureTiles(source)
    }

    /// One tile of `source`, decoded on the decode queue at its own size: a
    /// viewer holds the few it draws, so the store caches none.
    public func pictureTile(
        _ source: BridgeCoverImageSource,
        level: UInt32,
        x: UInt32,
        y: UInt32
    ) async throws -> CGImage {
        let data = try await fetchPictureTile(source, level, x, y)
        return try await ImageLoader.loadTile(data: data, queue: decodeQueue)
    }

    /// Decode `contents` for `slot` into the cache, so a view that mounts
    /// later draws the art on its first frame instead of a loading placeholder.
    ///
    /// For art the app already knows it is about to show somewhere the user has
    /// not looked yet. Each entry costs a cache lookup once it is warm, and a
    /// failure is logged and skipped rather than failing the rest — warming is
    /// about what a later frame draws, and that frame's own load reports the
    /// failure where it can be seen.
    public func warm(
        _ contents: [ImageContent],
        slot: ImageSlot
    ) async {
        for content in contents {
            if cachedImage(
                content,
                slot: slot
            ) != nil {
                continue
            }
            do {
                _ = try await image(
                    content,
                    slot: slot,
                    turn: ImageTurn(.prefetch)
                )
            }
            catch is CancellationError {
                return
            }
            catch {
                logger.warning(
                    """
                    Failed to warm \
                    \(content.description): \
                    \(String(reflecting: error))
                    """
                )
            }
        }
    }

    /// `content`'s bytes, fetched for a decode into `slot`: the copy that
    /// fills it, where the content has copies. Nil when no such image exists.
    func decodeSource(
        for content: ImageContent,
        slot: BridgePictureSlot,
        turn: BridgePictureTurnSignal
    ) async throws -> Data? {
        switch content {
        case .libraryImage(let image):
            guard
                let bytes = try await fetchLibraryImageBytes(
                    image,
                    slot
                )
            else {
                logger.warning(
                    "Missing library image bytes for \(image.imageType) \(image.id)"
                )
                return nil
            }
            return bytes
        case .releaseImage(let releaseId, let source):
            return try await fetchReleaseImageBytes(
                releaseId,
                source,
                slot
            )
        case .remote(let image):
            guard
                let bytes = try await fetchRemoteImage(
                    image,
                    slot
                )
            else {
                logger.debug("No provider art is served at \(image.url)")
                return nil
            }
            return bytes
        case .localFile(let file):
            return try await fetchPicture(
                .local(file: file),
                slot,
                turn
            )
        case .embeddedCover(let candidateKey, let hash):
            return try await fetchPicture(
                .embedded(candidateKey: candidateKey, hash: hash),
                slot,
                turn
            )
        case .avatar(let person, _):
            return try await fetchAvatarBytes(person)
        case .catalogCover(let url):
            guard let bytes = try await fetchCatalogCover(url) else {
                logger.debug("No cover is served at \(url)")
                return nil
            }
            return bytes
        }
    }
}

extension ImageStore {
    /// Cache key for a decoded image: its content identity plus the decode
    /// resolution and the slot's fit, so the now-playing bar's 48pt decode
    /// never serves the detail view's 400pt slot, and a slot that shows a
    /// whole picture never serves one that crops it.
    fileprivate func cacheKey(
        _ content: ImageContent,
        slot: ImageSlot
    ) -> String {
        "\(referenceToken(for: content))#\(slot.pixels)#\(slot.fit)"
    }

    /// The content reference the caller supplied.
    fileprivate func referenceToken(for content: ImageContent) -> String {
        switch content {
        case .libraryImage(let image):
            return Self.libraryToken(image)
        case .releaseImage(_, let source):
            switch source {
            case .cover(let image):
                // A cover slot IS the release's curated cover; its version
                // moves whenever the bytes do.
                return Self.libraryToken(image)
            case .releaseFile(let fileId):
                // A release file's bytes are immutable per id: an import mints
                // a fresh id per file and a re-import mints new ones, so an id
                // never comes to name different bytes.
                return "file:\(fileId)"
            case .embeddedPicture(let pictureId):
                // An embedded picture's bytes are immutable per id, as a
                // release file's are.
                return "embedded-picture:\(pictureId)"
            }
        case .remote(let image):
            // The original names the image; the pixel size and fit beside it in
            // the key already separate the copies decoded for different slots.
            return "remote:\(image.url)"
        case .localFile(let file):
            return "local:\(Self.versionToken(file))"
        case .embeddedCover(_, let hash):
            // The hash names the bytes.
            return "embedded:\(hash)"
        case .avatar(let person, let version):
            return "avatar:\(person):\(version)"
        case .catalogCover(let url):
            // Core keeps one cover for an address, so the address names the
            // bytes.
            return "catalog-cover:\(url)"
        }
    }

    fileprivate static func versionToken(_ file: BridgeFileVersion) -> String {
        "\(file.path.base64EncodedString())@\(file.modifiedAtNs):\(file.size)"
    }

    fileprivate static func libraryToken(_ image: BridgeImageRef) -> String {
        "library:\(image.imageType):\(image.id):\(image.version)"
    }
}

/// A capability this `ImageStore` isn't wired for — the stub. Throwing
/// surfaces the misuse instead of masking it with empty bytes.
public struct ImageStoreUnavailable: Error {
    public init() {}
}

/// How far one load has come, which decides whether the last request to
/// leave it may cancel it. A decode that has started can't be interrupted, so
/// its load stays, and the next request for the same image joins it; a load
/// still fetching or waiting for a decode thread is cancelled and forgotten.
private final class LoadControl: @unchecked Sendable {
    private enum State {
        case waiting
        case decoding
        case cancelled
    }

    private let lock = NSLock()
    private var state = State.waiting

    /// The decode is about to start: false when the load was cancelled first.
    func beginDecoding() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        if state == .cancelled {
            return false
        }
        state = .decoding
        return true
    }

    /// Cancel the load unless its decode has started; true when cancelled.
    func cancelUnlessDecoding() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        if state == .decoding {
            return false
        }
        state = .cancelled
        return true
    }
}

typealias ImageResult = Result<DecodedImage?, any Error>
typealias ImagePresentation = @MainActor @Sendable (ImageResult) -> Void

private final class InFlightImageLoad: @unchecked Sendable {
    let control = LoadControl()
    let turn: LoadTurn
    /// The load's fetch and decode, which `start` begins once the first
    /// request has joined, so that the read follows that request's turn from
    /// its start. Set once, under the owning `InFlightImageLoads`' lock,
    /// before `join` returns.
    private var started: Task<ImageResult, Never>?
    /// The requests still waiting on this load. Guarded by the owning
    /// `InFlightImageLoads`' lock.
    fileprivate var waiters = 0
    fileprivate var presentations: [ObjectIdentifier: ImagePresentation] = [:]

    /// `first` is the turn of the request that starts the load.
    init(first: BridgePictureTurn) {
        turn = LoadTurn(first)
    }

    /// The load's task, which `join` started before it returned the load.
    var task: Task<ImageResult, Never> {
        guard let started else {
            preconditionFailure("a load's task starts before join returns")
        }
        return started
    }

    /// Begins the load's fetch and decode. `onEnd` runs when the task ends,
    /// however it ends.
    func start(
        _ operation:
            @escaping @Sendable (LoadControl, LoadTurn) async throws ->
            DecodedImage?,
        onEnd: @escaping @Sendable (ImageResult) async -> Void
    ) {
        let control = control
        let turn = turn
        started = Task {
            let result: ImageResult
            do {
                result = .success(try await operation(control, turn))
            }
            catch {
                result = .failure(error)
            }
            await onEnd(result)
            return result
        }
    }
}

/// One request's place among those sharing a load. It leaves the load once,
/// whether its request finishes or is cancelled.
private final class InFlightImageWaiter: @unchecked Sendable {
    let key: String
    /// Registration and cancellation share the loads' lock, so a request
    /// cancelled before registration cannot join a load.
    fileprivate var state = State.unregistered

    fileprivate enum State {
        case unregistered
        case waiting(InFlightImageLoad)
        case departed
    }

    init(key: String) {
        self.key = key
    }
}

/// Requests for one decoded cache entry share the same fetch and decode. A
/// load is forgotten when its task ends, and a later request finds the image
/// in the cache or, after a failure, starts a new load. The load runs while
/// some request still wants it. When the last waiting request is cancelled,
/// the load is cancelled and forgotten if its decode has not started, so a
/// tile scrolled away does not keep its read waiting in core. A load whose
/// decode has started stays, so the next request for it joins that decode.
private final class InFlightImageLoads: @unchecked Sendable {
    private let lock = NSLock()
    private var loads: [String: InFlightImageLoad] = [:]

    func join(
        _ waiter: InFlightImageWaiter,
        asking turn: ImageTurn,
        present: ImagePresentation?,
        operation:
            @escaping @Sendable (LoadControl, LoadTurn) async throws ->
            DecodedImage?
    ) -> (load: InFlightImageLoad, started: Bool)? {
        lock.lock()
        defer { lock.unlock() }
        guard case .unregistered = waiter.state else { return nil }
        let key = waiter.key
        let load: InFlightImageLoad
        let started: Bool
        if let current = loads[key] {
            load = current
            started = false
        }
        else {
            load = InFlightImageLoad(first: turn.current)
            loads[key] = load
            started = true
        }
        waiter.state = .waiting(load)
        load.waiters += 1
        let id = ObjectIdentifier(waiter)
        load.turn.add(id, asking: turn)
        load.presentations[id] = present
        // Attach the first request's turn before core starts the read.
        if started {
            load.start(operation) { [self, load] result in
                await ended(load, forKey: key, result: result)
            }
        }
        return (load, started)
    }

    /// The waiter's request has its answer.
    func finish(_ waiter: InFlightImageWaiter) {
        lock.lock()
        defer { lock.unlock() }
        _ = depart(waiter)
    }

    /// The waiter's request was cancelled. The last one to go cancels the
    /// load, unless its decode has started.
    func leave(_ waiter: InFlightImageWaiter) {
        lock.lock()
        defer { lock.unlock() }
        if let load = depart(waiter), load.waiters == 0,
            load.control.cancelUnlessDecoding()
        {
            forget(load, forKey: waiter.key)
            load.task.cancel()
        }
    }

    /// Retire the load and give its visible slots the result in one turn.
    private func ended(
        _ load: InFlightImageLoad,
        forKey key: String,
        result: ImageResult
    ) async {
        let hasPresentations = lock.withLock {
            forget(load, forKey: key)
            return !load.presentations.isEmpty
        }
        if hasPresentations {
            await MainActor.run {
                let presentations = lock.withLock {
                    Array(load.presentations.values)
                }
                for present in presentations { present(result) }
            }
        }
    }

    private func forget(_ load: InFlightImageLoad, forKey key: String) {
        if loads[key] === load {
            loads.removeValue(forKey: key)
        }
    }

    /// Stops the request and returns the load it left, if it was waiting.
    private func depart(_ waiter: InFlightImageWaiter) -> InFlightImageLoad? {
        let state = waiter.state
        waiter.state = .departed
        guard case .waiting(let load) = state else { return nil }
        load.waiters -= 1
        let id = ObjectIdentifier(waiter)
        load.turn.remove(id)
        load.presentations.removeValue(forKey: id)
        return load
    }
}

/// The decoded cache: images by key (the source's key and the pixel size),
/// bounded by their decoded byte cost.
///
/// `@unchecked Sendable` over `NSCache`: `PlatformImage` (NSImage/UIImage) is
/// documented thread-safe for reads after construction, and `NSCache` is
/// synchronized internally.
final class DecodedImageCache: @unchecked Sendable {
    private static let bytesPerPixel = 4

    private let cache: NSCache<NSString, DecodedImage>

    init(totalCostLimit: Int) {
        let cache = NSCache<NSString, DecodedImage>()
        cache.totalCostLimit = totalCostLimit
        self.cache = cache
    }

    func image(for key: String) -> DecodedImage? {
        cache.object(forKey: key as NSString)
    }

    func store(_ image: DecodedImage, for key: String) {
        cache.setObject(
            image,
            forKey: key as NSString,
            cost: Self.decodedByteCost(of: image)
        )
        #if DEBUG
            NotificationCenter.default.post(name: Self.didStore, object: nil)
        #endif
    }

    #if DEBUG
        static let didStore = Notification.Name("ImageStore.didStoreImage")
    #endif

    static func decodedByteCost(of image: DecodedImage) -> Int {
        decodedByteCost(of: image.bitmap)
    }

    private static func decodedByteCost(of cgImage: CGImage) -> Int {
        decodedByteCost(width: cgImage.width, height: cgImage.height)
    }

    private static func decodedByteCost(width: Int, height: Int) -> Int {
        guard width > 0, height > 0 else {
            preconditionFailure("decoded image dimensions must be positive")
        }

        let (pixels, pixelsOverflow) =
            width.multipliedReportingOverflow(by: height)
        let (bytes, bytesOverflow) =
            pixels.multipliedReportingOverflow(by: bytesPerPixel)
        if pixelsOverflow || bytesOverflow {
            preconditionFailure("decoded image byte cost overflow")
        }
        return bytes
    }
}

extension ImageStore {
    // Provider art and an import candidate's pictures are the desktop's: a
    // phone's bindings hold neither fetch, and no phone screen draws either.
    #if os(macOS)
        /// Provider art's bytes, fetched through `handle`.
        private static func remoteImages(
            _ handle: any AppHandleProtocol
        )
            -> @Sendable (BridgeRemoteImageSet, BridgePictureSlot) async throws
            -> Data?
        {
            {
                guard
                    let bytes = try await handle.import()
                        .fetchRemoteImageBytes(
                            image: $0,
                            slot: $1
                        )
                else {
                    return nil
                }
                return Data(bytes)
            }
        }

        /// An import candidate's picture's bytes, read through `handle`.
        private static func pictures(
            _ handle: any AppHandleProtocol
        )
            -> @Sendable (
                BridgeCoverImageSource, BridgePictureSlot,
                BridgePictureTurnSignal
            )
            async throws -> Data
        {
            {
                Data(
                    try await handle.import()
                        .picture(
                            source: $0,
                            slot: $1,
                            turn: $2
                        )
                )
            }
        }
    #else
        private static func remoteImages(
            _: any AppHandleProtocol
        )
            -> @Sendable (BridgeRemoteImageSet, BridgePictureSlot) async throws
            -> Data?
        {
            { _, _ in throw ImageStoreUnavailable() }
        }

        private static func pictures(
            _: any AppHandleProtocol
        )
            -> @Sendable (
                BridgeCoverImageSource, BridgePictureSlot,
                BridgePictureTurnSignal
            )
            async throws -> Data
        {
            { _, _, _ in throw ImageStoreUnavailable() }
        }
    #endif
}
