import AppKit
import BaeKitStore
import Foundation
import Testing
import os

@testable import BaeKit
@testable import BaeKitServices
@testable import ShotsHarness
@testable import baeTestSupport

private func makeDecodedImage(width: Int, height: Int) throws -> DecodedImage {
    let colorSpace = CGColorSpaceCreateDeviceRGB()
    let context = try #require(
        CGContext(
            data: nil,
            width: width,
            height: height,
            bitsPerComponent: 8,
            bytesPerRow: width * 4,
            space: colorSpace,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        )
    )
    context.setFillColor(CGColor(gray: 0, alpha: 1))
    context.fill(CGRect(x: 0, y: 0, width: width, height: height))
    let cgImage = try #require(context.makeImage())
    return DecodedImage(
        image: NSImage(
            cgImage: cgImage,
            size: NSSize(width: width, height: height)
        ),
        bitmap: cgImage
    )
}

/// A slot `pointSize` wide, on a display of two pixels a point, that crops its
/// picture to fill itself.
func croppingSlot(_ pointSize: CGFloat) -> ImageSlot {
    ImageSlot(pointSize: pointSize, fit: .cover, displayScale: 2)
}

func coverRef(version: String) -> BridgeImageRef {
    BridgeImageRef(id: "rel-1", version: version, imageType: .cover)
}

private actor FetchCount {
    private var value = 0

    func increment() {
        value += 1
    }

    func read() -> Int {
        value
    }
}

/// A fetch that waits until it is cancelled, announcing its start and its
/// cancellation.
private final class CancellableFetch: Sendable {
    enum Event: Sendable {
        case started
        case cancelled
    }

    let events: AsyncStream<Event>
    private let continuation: AsyncStream<Event>.Continuation

    init() {
        (events, continuation) = AsyncStream.makeStream()
    }

    func wait() async throws {
        continuation.yield(.started)
        do {
            try await Task.sleep(for: .seconds(600))
        }
        catch {
            continuation.yield(.cancelled)
            throw error
        }
    }
}

/// Runs its jobs one at a time, in the order they were enqueued.
final class SerialTaskExecutor: TaskExecutor {
    let queue = DispatchQueue(
        label: "ImageStoreTests.SerialTaskExecutor"
    )

    func enqueue(_ job: consuming ExecutorJob) {
        let job = UnownedJob(job)
        queue.async {
            job.runSynchronously(on: self.asUnownedTaskExecutor())
        }
    }
}

private actor PictureAsks {
    private(set) var asks: [String] = []

    func record(_ pixels: UInt32, _ turn: BridgePictureTurn) {
        let size = "\(pixels) px"
        let turnName =
            switch turn {
            case .focused: "focused"
            case .visible: "visible"
            case .prefetch: "prefetch"
            }
        asks.append("\(size) \(turnName)")
    }
}

/// The names of the decodes, in the order they ran.
private final class DecodeOrder: Sendable {
    private let recorded = OSAllocatedUnfairLock<[String]>(initialState: [])

    var names: [String] { recorded.withLock { $0 } }

    func record(_ name: String) {
        recorded.withLock { $0.append(name) }
    }
}

private actor PixelReads {
    private(set) var pixels: [UInt32] = []

    func record(_ value: UInt32) {
        pixels.append(value)
    }
}

@Suite("ImageStore cache")
struct ImageStoreCacheTests {
    @Test(
        "cachedImage is nil before a load and serves the decoded instance after"
    )
    func cachedImageRoundTrip() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        #expect(
            store.cachedImage(content, slot: croppingSlot(56)) == nil
        )

        let loaded = try #require(
            try await store.image(content, slot: croppingSlot(56))
        )

        #expect(
            store.cachedImage(content, slot: croppingSlot(56))
                === loaded
        )
    }

    @MainActor
    @Test("a cancelled presentation of a cached picture never runs")
    func cancelledCachedPresentationDoesNotRun() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })
        let content = ImageContent.libraryImage(coverRef(version: "1"))
        _ = try await store.image(content, slot: croppingSlot(56))
        var presented = 0

        // The task starts once this case suspends, already cancelled.
        let presentation = Task {
            await store.presentImage(content, slot: croppingSlot(56)) {
                _ in
                presented += 1
            }
        }
        presentation.cancel()
        await presentation.value

        #expect(presented == 0)
    }

    @Test("a cropped picture decodes until its shorter side fills the slot")
    func aCroppedPictureDecodesUntilItsShorterSideFillsTheSlot() async throws {
        let bytes = try PngFixture.bytes(width: 600, height: 500)
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        let cropped = try #require(
            try await store.image(content, slot: croppingSlot(64))
        )

        #expect(cropped.bitmap.height == 128)
    }

    @Test("one picture asked for cropped and whole is decoded for each")
    func aPictureAskedForBothWaysIsDecodedForEach() async throws {
        let bytes = try PngFixture.bytes(width: 600, height: 500)
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        let cropped = try #require(
            try await store.image(content, slot: croppingSlot(64))
        )
        let whole = try #require(
            try await store.image(
                content,
                slot: ImageSlot(pointSize: 64, fit: .contain, displayScale: 2)
            )
        )

        #expect(whole !== cropped)
        #expect(whole.bitmap.width == 128)
    }

    @Test("cachedImage misses on a different pixel size")
    func cachedImageKeysOnPixelSize() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        _ = try await store.image(content, slot: croppingSlot(56))

        #expect(
            store.cachedImage(content, slot: croppingSlot(400)) == nil
        )
    }

    @Test(
        "provider art is fetched for the slot's pixel size"
    )
    func remoteArtIsFetchedForTheSlotsPixelSize() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let asked = PixelReads()
        let store = ImageStore(fetchRemoteImage: { _, slot in
            await asked.record(slot.pixels)
            return bytes
        })
        let content = ImageContent.remote(
            BridgeRemoteImageSet(
                url: "https://images.example/front.jpg",
                downscaled: [
                    BridgeDownscaledCopy(
                        url: "https://images.example/front-150.jpg",
                        maxEdge: 150
                    )
                ]
            )
        )

        _ = try await store.image(content, slot: croppingSlot(40))
        _ = try await store.image(content, slot: croppingSlot(260))

        #expect(await asked.pixels == [80, 520])
    }

    @Test(
        "a picture of the import list is asked of core at the slot's pixels, and a warm as a prefetch"
    )
    func importPicturesAskCoreForTheSlotsPixels() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let asked = PictureAsks()
        let store = ImageStore(fetchPicture: { _, slot, turn in
            await asked.record(slot.pixels, turn.turn())
            return bytes
        })
        let content = ImageContent.localFile(
            BridgeFileVersion(
                path: Data("/folder/front.png".utf8),
                size: 1_000,
                modifiedAtNs: 1_000
            )
        )

        _ = try await store.image(content, slot: croppingSlot(40))
        await store.warm([content], slot: croppingSlot(90))

        #expect(
            await asked.asks == [
                "80 px visible", "180 px prefetch",
            ]
        )
    }

    @Test("a library image with no bytes resolves to nothing")
    func absentLibraryImageResolvesToNil() async throws {
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in nil })
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        #expect(
            try await store.image(content, slot: croppingSlot(56))
                == nil
        )
    }

    @Test("concurrent requests share one fetch and decode")
    func concurrentRequestsShareLoad() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let fetchCount = FetchCount()
        let gate = FetchGate()
        let pending = UnansweredCount(includesInProcessTotal: false)
        let store = ImageStore(
            fetchLibraryImageBytes: { _, _ in
                await fetchCount.increment()
                await gate.pass()
                return bytes
            },
            unanswered: pending
        )
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        // Both requests and this body share one serial executor. Each request
        // runs until it waits on a load, and the yield queues this body behind
        // them, so the fetch is let go only once both requests are in flight.
        let images = try await withTaskExecutorPreference(
            SerialTaskExecutor()
        ) {
            async let first = store.image(content, slot: croppingSlot(56))
            async let second = store.image(content, slot: croppingSlot(56))
            await Task.yield()
            #expect(store.unansweredImages == 2)
            #expect(pending.value == 1)
            await gate.open()
            return try await [first, second]
        }
        #expect(pending.value == 0)
        #expect(images[0] === images[1])
        #expect(await fetchCount.read() == 1)
    }

    /// A tile scrolled away stops wanting its cover. The read it started
    /// waits in core until storage connects, so it is cancelled with its last
    /// request rather than left waiting.
    @Test("cancelling the last request for a load cancels its fetch")
    func lastCancelledRequestCancelsTheFetch() async throws {
        let fetch = CancellableFetch()
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in
            try await fetch.wait()
            return nil
        })
        let content = ImageContent.libraryImage(coverRef(version: "1"))
        let executor = SerialTaskExecutor()

        // Both requests join the one load before either is cancelled.
        let (first, second) = await withTaskExecutorPreference(executor) {
            let first = Task(executorPreference: executor) {
                try await store.image(content, slot: croppingSlot(56))
            }
            let second = Task(executorPreference: executor) {
                try await store.image(content, slot: croppingSlot(56))
            }
            await Task.yield()
            return (first, second)
        }
        var events = fetch.events.makeAsyncIterator()
        #expect(await events.next() == .started)

        first.cancel()
        second.cancel()
        #expect(await events.next() == .cancelled)
        await #expect(throws: CancellationError.self) {
            try await second.value
        }
        _ = try? await first.value
    }

    @Test("cancelling one of two requests for a load leaves the load running")
    func cancelledRequestLeavesTheSharedFetchRunning() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let gate = FetchGate()
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in
            await gate.pass()
            try Task.checkCancellation()
            return bytes
        })
        let content = ImageContent.libraryImage(coverRef(version: "1"))
        let executor = SerialTaskExecutor()

        let (first, second) = await withTaskExecutorPreference(executor) {
            let first = Task(executorPreference: executor) {
                try await store.image(content, slot: croppingSlot(56))
            }
            let second = Task(executorPreference: executor) {
                try await store.image(content, slot: croppingSlot(56))
            }
            await Task.yield()
            return (first, second)
        }

        first.cancel()
        await gate.open()
        #expect(try await second.value != nil)
        _ = try? await first.value
    }

    /// A failed fetch leaves nothing behind — no cached failure, no load still
    /// registered in flight — so asking again goes back to the source.
    @Test(
        "a failed load is asked again, not answered from a remembered failure"
    )
    func failedLoadIsAskedAgain() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let fetchCount = FetchCount()
        let store = ImageStore(fetchRemoteImage: { _, _ in
            await fetchCount.increment()
            if await fetchCount.read() == 1 {
                throw URLError(.badServerResponse)
            }
            return bytes
        })
        let content = ImageContent.remote(
            BridgeRemoteImageSet(
                url: "https://images.example/front.jpg",
                downscaled: []
            )
        )

        await #expect(throws: URLError.self) {
            try await store.image(content, slot: croppingSlot(56))
        }
        #expect(
            try await store.image(content, slot: croppingSlot(56))
                != nil
        )
        #expect(await fetchCount.read() == 2)
    }
}

extension ImageStoreCacheTests {
    @Test("a cropped picture is asked for once, with its fit")
    func aCroppedPictureIsAskedForOnceWithItsFit() async throws {
        let bytes = try PngFixture.bytes(width: 230, height: 192)
        let asked = Recorded([BridgePictureSlot]())
        let store = ImageStore(fetchPicture: { _, slot, _ in
            asked.change { $0.append(slot) }
            return bytes
        })
        let content = ImageContent.localFile(
            BridgeFileVersion(
                path: Data("/folder/front.png".utf8),
                size: 1_000,
                modifiedAtNs: 1_000
            )
        )

        let cropped = try #require(
            try await store.image(content, slot: croppingSlot(96))
        )

        #expect(asked.value == [BridgePictureSlot(pixels: 192, fit: .cover)])
        #expect(cropped.bitmap.width == 230)
        #expect(cropped.bitmap.height == 192)
    }
}

/// Holds each decode that starts on a queue until `release`, and says
/// when one has started.
private final class DecodeHold: Sendable {
    private let started = DispatchSemaphore(value: 0)
    private let released = DispatchSemaphore(value: 0)

    func install(on queue: ImageDecodeQueue) {
        queue.beforeRun = { [started, released] in
            started.signal()
            released.wait()
        }
    }

    func waitUntilStarted() async {
        await withCheckedContinuation { continuation in
            DispatchQueue.global()
                .async { [started] in
                    started.wait()
                    continuation.resume()
                }
        }
    }

    func release() {
        released.signal()
    }
}

@Suite("ImageStore decoding")
struct ImageStoreDecodingTests {
    @Test("a picture with an EXIF orientation decodes upright, in its colors")
    func decodesUprightBgra() async throws {
        // A PNG of a red pixel left of a blue one, with EXIF orientation 6,
        // which turns it a quarter clockwise.
        let bytes = Data([
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0,
            0, 2, 0, 0, 0, 1, 8, 6, 0, 0, 0, 244, 34, 127, 138, 0, 0, 0, 26,
            101, 88, 73, 102, 73, 73, 42, 0, 8, 0, 0, 0, 1, 0, 18, 1, 3, 0, 1,
            0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 183, 72, 17, 41, 0, 0, 0, 14, 73,
            68, 65, 84, 120, 156, 99, 248, 207, 192, 0, 66, 255, 1, 15, 249, 3,
            253, 133, 17, 153, 118, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96,
            130,
        ])
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })

        let decoded = try #require(
            try await store.image(
                .libraryImage(coverRef(version: "1")),
                slot: croppingSlot(56)
            )
        )

        #expect(decoded.bitmap.width == 1)
        #expect(decoded.bitmap.height == 2)
        // The top pixel, then the bottom one, as red, green, blue and alpha.
        let sRGB = try #require(CGColorSpace(name: CGColorSpace.sRGB))
        let context = try #require(
            CGContext(
                data: nil,
                width: 1,
                height: 2,
                bitsPerComponent: 8,
                bytesPerRow: 4,
                space: sRGB,
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            )
        )
        context.draw(
            decoded.bitmap,
            in: CGRect(x: 0, y: 0, width: 1, height: 2)
        )
        let drawn = try #require(context.data)
        let pixels = [UInt8](UnsafeRawBufferPointer(start: drawn, count: 8))
        #expect(pixels == [255, 0, 0, 255, 0, 0, 255, 255])
    }

    private let content = ImageContent.libraryImage(coverRef(version: "1"))

    @Test("every decode runs on the decode queue, off Swift's shared threads")
    func decodesRunOnTheDecodeQueue() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let queue = ImageDecodeQueue(width: 2)
        let store = ImageStore(
            fetchLibraryImageBytes: { _, _ in bytes },
            decodeQueue: queue
        )

        _ = try await store.image(content, slot: croppingSlot(56))

        #expect(queue.runs.count == 1)
        #expect(queue.runs.allSatisfy { $0.onQueue && !$0.onMainThread })
    }

    @Test(
        "a decode of a picture of the import list runs on the decode queue too"
    )
    func localFileDecodesRunOnTheDecodeQueue() async throws {
        let directory = try temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let file = directory.appendingPathComponent("candidate.png")
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        try bytes.write(to: file)
        let queue = ImageDecodeQueue(width: 2)
        let store = ImageStore(
            fetchPicture: { _, _, _ in bytes },
            decodeQueue: queue
        )

        _ = try await store.image(
            .localFile(
                BridgeFileVersion(
                    path: file.pathBytes,
                    size: UInt64(bytes.count),
                    modifiedAtNs: 1_000
                )
            ),
            slot: croppingSlot(56)
        )

        #expect(queue.runs.count == 1)
        #expect(queue.runs.allSatisfy { $0.onQueue && !$0.onMainThread })
    }

    @Test("no more decodes start than the queue's width, until one ends")
    func decodesRunAtMostWidthAtOnce() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let queue = ImageDecodeQueue(width: 2)
        let hold = DecodeHold()
        hold.install(on: queue)
        let store = ImageStore(
            fetchLibraryImageBytes: { _, _ in bytes },
            decodeQueue: queue
        )
        let loads = (0..<8)
            .map { index in
                Task {
                    try await store.image(
                        .libraryImage(coverRef(version: "v\(index)")),
                        slot: croppingSlot(56)
                    )
                }
            }

        await hold.waitUntilStarted()
        await hold.waitUntilStarted()
        #expect(queue.runs.count == 2, "two decodes are held; no third started")

        for _ in loads { hold.release() }
        for load in loads { _ = try await load.value }
        #expect(queue.runs.count == 8)
    }

    /// The last request for a decode that is under way is cancelled, and the
    /// same image is asked for again: the second request takes the running
    /// decode instead of starting another.
    @Test("a request after the last one was cancelled joins the running decode")
    func requestAfterCancelJoinsTheRunningDecode() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let queue = ImageDecodeQueue(width: 2)
        let hold = DecodeHold()
        hold.install(on: queue)
        let fetches = Counter()
        let store = ImageStore(
            fetchLibraryImageBytes: { _, _ in
                fetches.increment()
                return bytes
            },
            decodeQueue: queue
        )
        let content = content

        let first = Task {
            try await store.image(content, slot: croppingSlot(56))
        }
        await hold.waitUntilStarted()
        first.cancel()
        let second = Task {
            try await store.image(content, slot: croppingSlot(56))
        }
        hold.release()

        #expect(try await second.value != nil)
        _ = try? await first.value
        #expect(queue.runs.count == 1)
        #expect(fetches.count == 1)
    }

    /// A decode that has not started when its last request leaves is dropped:
    /// the request that follows starts the one decode.
    @Test(
        "cancelling the last request before its decode starts drops the decode"
    )
    @MainActor
    func cancelBeforeTheDecodeStartsDropsIt() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let queue = ImageDecodeQueue(width: 1)
        let hold = DecodeHold()
        hold.install(on: queue)
        let store = ImageStore(
            fetchLibraryImageBytes: { _, _ in bytes },
            decodeQueue: queue
        )
        let blocker = Task {
            try await store.image(
                .libraryImage(coverRef(version: "blocker")),
                slot: croppingSlot(56)
            )
        }
        await hold.waitUntilStarted()
        let content = content

        let waiting = Task {
            try await store.image(content, slot: croppingSlot(56))
        }
        try await Wait.until { store.unansweredImages == 2 }
        waiting.cancel()
        await #expect(throws: CancellationError.self) {
            try await waiting.value
        }
        hold.release()
        _ = try await blocker.value

        // Nothing waits for the dropped decode, so the next request runs it.
        hold.release()
        #expect(
            try await store.image(content, slot: croppingSlot(56))
                != nil
        )
        #expect(queue.runs.count == 2)
    }
}

@Suite("ImageStore turns")
struct ImageStoreTurnTests {
    /// Core reads at the turn the signal says, so the signal follows the
    /// requests that share the load while its read runs.
    @Test(
        "a load asks the highest turn of the requests that wait on it, as they change"
    )
    func aLoadAsksTheHighestTurnOfItsRequests() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let gate = FetchGate()
        let (signals, asked) = AsyncStream<BridgePictureTurnSignal>
            .makeStream()
        let store = ImageStore(fetchPicture: { _, _, turn in
            asked.yield(turn)
            await gate.pass()
            return bytes
        })
        let content = ImageContent.localFile(
            BridgeFileVersion(
                path: Data("/folder/front.png".utf8),
                size: 1_000,
                modifiedAtNs: 1_000
            )
        )
        let thumbnail = ImageTurn(.visible)
        let first = Task {
            try await store.image(
                content,
                slot: croppingSlot(56),
                turn: thumbnail
            )
        }
        var read = signals.makeAsyncIterator()
        let signal = try #require(await read.next())
        #expect(signal.turn() == .visible)

        thumbnail.set(.focused)
        #expect(signal.turn() == .focused)
        thumbnail.set(.visible)
        #expect(signal.turn() == .visible)

        // The request joins the load before this body goes on.
        let executor = SerialTaskExecutor()
        let second = await withTaskExecutorPreference(executor) {
            let second = Task(executorPreference: executor) {
                try await store.image(
                    content,
                    slot: croppingSlot(56),
                    turn: ImageTurn(.focused)
                )
            }
            await Task.yield()
            return second
        }
        #expect(signal.turn() == .focused)
        second.cancel()
        #expect(signal.turn() == .visible)

        await gate.open()
        #expect(try await first.value != nil)
        _ = try? await second.value
        asked.finish()
        #expect(await read.next() == nil, "one read served both")
    }

    @Test("a waiting decode of a higher turn starts first")
    func aHigherTurnDecodesFirst() async throws {
        let queue = ImageDecodeQueue(width: 1)
        let hold = DecodeHold()
        hold.install(on: queue)
        let order = DecodeOrder()
        let blocker = Task {
            try await queue.run(DecodeAdmission(turn: { .visible })) {
                order.record("blocker")
            }
        }
        await hold.waitUntilStarted()
        let chosen = ImageTurn(.visible)
        let requests = [
            ("prefetch", ImageTurn(.prefetch)),
            ("visible", ImageTurn(.visible)),
            ("chosen", chosen),
        ]
        // Each request joins the line before the next one asks.
        let executor = SerialTaskExecutor()
        let waiting = await withTaskExecutorPreference(executor) {
            var waiting: [Task<Void, Error>] = []
            for (name, turn) in requests {
                waiting.append(
                    Task(executorPreference: executor) {
                        let admission = DecodeAdmission(turn: { turn.current })
                        try await queue.run(admission) {
                            order.record(name)
                        }
                    }
                )
                await Task.yield()
            }
            return waiting
        }
        // The person looks at the picture of the last request now.
        chosen.set(.focused)

        for _ in 0...waiting.count { hold.release() }
        try await blocker.value
        for task in waiting { try await task.value }

        #expect(order.names == ["blocker", "chosen", "visible", "prefetch"])
    }
}

@Suite("ImageStore content identity")
struct ImageStoreContentIdentityTests {
    @Test("a new content version misses the previous version's decode")
    func versionBumpMisses() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })

        _ = try await store.image(
            .libraryImage(coverRef(version: "1")),
            slot: croppingSlot(56)
        )

        #expect(
            store.cachedImage(
                .libraryImage(coverRef(version: "2")),
                slot: croppingSlot(56)
            ) == nil
        )
    }

    @Test("a cover slot and the same cover read directly share a version key")
    func coverSlotKeysOnItsVersion() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let store = ImageStore(fetchReleaseImageBytes: { _, _, _ in bytes })
        let slot = ImageContent.releaseImage(
            releaseId: "rel-1",
            source: .cover(image: coverRef(version: "1"))
        )

        _ = try await store.image(slot, slot: croppingSlot(56))
        #expect(store.cachedImage(slot, slot: croppingSlot(56)) != nil)

        #expect(
            store.cachedImage(
                .releaseImage(
                    releaseId: "rel-1",
                    source: .cover(image: coverRef(version: "2"))
                ),
                slot: croppingSlot(56)
            ) == nil,
            "a replaced cover moves the slot's key"
        )
    }

    @Test(
        "an unchanged file version is served from the cache without asking core again"
    )
    func unchangedLocalFileHitsTheCache() async throws {
        let directory = try temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let file = directory.appendingPathComponent("candidate.png")
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        try bytes.write(to: file)
        let version = BridgeFileVersion(
            path: file.pathBytes,
            size: UInt64(bytes.count),
            modifiedAtNs: 1_000
        )

        let asked = Counter()
        let store = ImageStore(fetchPicture: { _, _, _ in
            asked.increment()
            return bytes
        })
        let content = ImageContent.localFile(version)
        #expect(
            store.cachedImage(content, slot: croppingSlot(56)) == nil
        )
        let loaded = try #require(
            try await store.image(content, slot: croppingSlot(56))
        )
        #expect(asked.count == 1)

        #expect(
            store.cachedImage(content, slot: croppingSlot(56))
                === loaded
        )
        #expect(
            try await store.image(content, slot: croppingSlot(56))
                === loaded
        )
        #expect(asked.count == 1, "the second draw is the cached decode")
    }

    @Test("a new modification time at the same path is a new decode")
    func changedModificationTimeMissesTheCache() async throws {
        let directory = try temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let file = directory.appendingPathComponent("candidate.png")
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        try bytes.write(to: file)
        let scanned = BridgeFileVersion(
            path: file.pathBytes,
            size: UInt64(bytes.count),
            modifiedAtNs: 1_000
        )
        let rescanned = BridgeFileVersion(
            path: file.pathBytes,
            size: UInt64(bytes.count),
            modifiedAtNs: 2_000
        )

        let store = ImageStore(fetchPicture: { _, _, _ in bytes })
        let original = try #require(
            try await store.image(.localFile(scanned), slot: croppingSlot(56))
        )

        #expect(
            store.cachedImage(
                .localFile(rescanned),
                slot: croppingSlot(56)
            ) == nil,
            "the rescanned version names new content"
        )
        let replaced = try #require(
            try await store.image(.localFile(rescanned), slot: croppingSlot(56))
        )
        #expect(replaced !== original)
        #expect(
            store.cachedImage(
                .localFile(rescanned),
                slot: croppingSlot(56)
            ) === replaced
        )
    }

    @Test("an embedded picture is fetched once per hash")
    func embeddedCoverIsFetchedOncePerHash() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let fetches = Counter()
        let store = ImageStore(fetchPicture: { source, _, _ in
            guard case .embedded(let candidateKey, let hash) = source else {
                Issue.record("embedded picture asked for as \(source)")
                throw ImageStoreUnavailable()
            }
            #expect(candidateKey == Data("/candidate".utf8))
            #expect(hash == "aa11")
            fetches.increment()
            return bytes
        })
        let content = ImageContent.embeddedCover(
            candidateKey: Data("/candidate".utf8),
            hash: "aa11"
        )

        let loaded = try #require(
            try await store.image(content, slot: croppingSlot(56))
        )
        #expect(
            store.cachedImage(content, slot: croppingSlot(56))
                === loaded
        )
        _ = try await store.image(content, slot: croppingSlot(56))
        #expect(fetches.count == 1, "the second draw is the cached decode")

        let other = ImageContent.embeddedCover(
            candidateKey: Data("/candidate".utf8),
            hash: "bb22"
        )
        #expect(
            store.cachedImage(other, slot: croppingSlot(56)) == nil,
            "another picture is other content"
        )
    }
}

private func temporaryDirectory() throws -> URL {
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent(UUID().uuidString)
    try FileManager.default.createDirectory(
        at: directory,
        withIntermediateDirectories: true
    )
    return directory
}

@Suite("DecodedImageCache")
struct DecodedImageCacheTests {
    @Test("stores images by key and computes decoded byte cost")
    func storesImagesByKeyAndComputesDecodedByteCost() throws {
        let cache = DecodedImageCache(totalCostLimit: 1024)
        let firstImage = try makeDecodedImage(width: 2, height: 3)
        let secondImage = try makeDecodedImage(width: 4, height: 5)

        #expect(DecodedImageCache.decodedByteCost(of: firstImage) == 24)
        #expect(DecodedImageCache.decodedByteCost(of: secondImage) == 80)

        cache.store(firstImage, for: "cover-a")
        cache.store(secondImage, for: "cover-b")

        #expect(cache.image(for: "cover-a") === firstImage)
        #expect(cache.image(for: "cover-b") === secondImage)
    }
}
