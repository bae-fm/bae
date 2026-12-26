import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Observation
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeTestSupport

/// What a lightbox's load of its image ends in when the image will not load:
/// core's error, which says whether trying again can help, or no error when
/// nothing says it can.
@MainActor
struct LightboxImageLoadTests {
    private let image = ImageContent.remote(
        BridgeRemoteImageSet(
            url: "https://images.example/front.png",
            downscaled: []
        )
    )

    private func failure(
        of images: ImageStore,
        reportingTo reporter: RecordingBugReporter = RecordingBugReporter()
    ) async -> LightboxFailure? {
        let load = LightboxImageLoad()
        await load.load(
            image,
            from: images,
            slot: ImageSlot(pointSize: 400, fit: .contain, displayScale: 2),
            ask: images.ask(),
            bugReporter: BugReports(reporter)
        )
        guard case .failed(let failure) = load.phase else { return nil }
        return failure
    }

    @Test("Another size of the same image keeps the picture until it arrives")
    func anotherSizeOfTheSameImageKeepsThePictureUntilItArrives() async throws {
        let line = OwedAnswers()
        defer { line.close() }
        let handle = FakeAppHandle(
            line: line,
            pictureBytes: try PngFixture.bytes(width: 1600, height: 1600)
        )
        let images = ImageStore(handle: handle, unanswered: line.unanswered)
        let load = LightboxImageLoad.withoutLiveText()
        let picture = ImageContent.releaseImage(
            releaseId: "release",
            source: .releaseFile(fileId: "front.png")
        )
        func ask(points: CGFloat) async {
            await load.load(
                picture,
                from: images,
                slot: ImageSlot(
                    pointSize: points,
                    fit: .contain,
                    displayScale: 2
                ),
                ask: images.ask(),
                bugReporter: BugReports(RecordingBugReporter())
            )
        }

        try await line.answering { await ask(points: 400) }
        let small = try #require(load.phase(for: picture).image)

        let larger = Task { await ask(points: 800) }
        try await Wait.until { line.owed == 1 }
        #expect(load.phase(for: picture).image === small)
        line.handOnNext()
        await larger.value

        let large = try #require(load.phase(for: picture).image)
        #expect(large.bitmap.width > small.bitmap.width)
    }

    @Test("A new image's phase changes only with the store's answer")
    func aNewImagesPhaseChangesOnlyWithTheStoresAnswer() async throws {
        let line = OwedAnswers()
        defer { line.close() }
        let handle = FakeAppHandle(
            line: line,
            pictureBytes: try PngFixture.bytes(width: 64, height: 64)
        )
        let images = ImageStore(handle: handle, unanswered: line.unanswered)
        let load = LightboxImageLoad.withoutLiveText()
        func picture(_ fileId: String) -> ImageContent {
            .releaseImage(
                releaseId: "release",
                source: .releaseFile(fileId: fileId)
            )
        }
        func show(_ fileId: String) async {
            await load.load(
                picture(fileId),
                from: images,
                slot: ImageSlot(
                    pointSize: 400,
                    fit: .contain,
                    displayScale: 2
                ),
                ask: images.ask(),
                bugReporter: BugReports(RecordingBugReporter())
            )
        }
        try await line.answering { await show("front.png") }
        let changed = Recorded(false)
        withObservationTracking {
            _ = load.phase(for: picture("back.png"))
        } onChange: {
            changed.change { $0 = true }
        }

        let next = Task { await show("back.png") }
        try await Wait.until { line.owed == 1 }
        #expect(!changed.value)
        line.handOnNext()
        await next.value

        #expect(changed.value)
    }

    @Test("A failure core reports keeps core's error and its say on a retry")
    func coreFailuresKeepTheirError() async throws {
        let images = ImageStore(fetchRemoteImage: { _, _ in
            throw BridgeError.Diagnostic(category: .internal, detail: "no")
        })

        let failure = try #require(await failure(of: images))

        #expect(failure.error?.detail != nil)
        #expect(!failure.offersRetry)
    }

    @Test("Bytes that do not decode fail with no error and no Retry")
    func undecodableBytesOfferNoRetry() async throws {
        let images = ImageStore(fetchRemoteImage: { _, _ in
            Data("not a picture".utf8)
        })

        #expect(await failure(of: images) == .undecodable)
    }

    @Test("An error that is not core's is a bug and offers no Retry")
    func otherErrorsAreBugs() async throws {
        let images = ImageStore(fetchRemoteImage: { _, _ in
            throw ImageStoreUnavailable()
        })

        let reporter = RecordingBugReporter()

        #expect(await failure(of: images, reportingTo: reporter) == .bug)
        #expect(reporter.operations == ["load a lightbox image"])
    }
}
