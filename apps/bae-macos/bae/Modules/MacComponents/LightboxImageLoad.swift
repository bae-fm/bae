import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import OSLog
import Observation
import VisionKit

private let logger = Logger.bae("LightboxImageLoad")

/// The image a lightbox shows, as it loads: decoded to fit the stage by the
/// image store, then read for Live Text, or failed. Whoever shows the
/// lightbox owns it, for as long as the lightbox can open there, so what
/// waits for the image watches `phase`.
@MainActor
@Observable
public final class LightboxImageLoad {
    /// A load that VisionKit reads the text of.
    public convenience init() {
        self.init(textReader: LiveTextReader())
    }

    init(textReader: LiveTextReader) {
        self.textReader = textReader
    }

    enum Phase {
        /// No image yet: its bytes are being found or decoded.
        case loading
        /// Decoded to fit the stage; Live Text is still reading it.
        case decoded(DecodedImage)
        /// Decoded and read for Live Text. No analysis when the read failed,
        /// which is logged and leaves the image without selectable text.
        case analysed(DecodedImage, ImageAnalysis?)
        /// No bytes for the image, or they would not read or decode; logged.
        case failed(LightboxFailure)
    }

    /// The image the last load was for; nil before the first and once the
    /// lightbox closes.
    private(set) var content: ImageContent?
    /// Reads text out of the picture and, once it is zoomed, the screen.
    let textReader: LiveTextReader
    /// How far core's read of the picture has got, which the stage's ring
    /// follows while a load runs. A stream takes one feed, so a load that
    /// fed it puts a new one here once it has its answer, while no ring
    /// shows: the next load then feeds the stream the ring already follows,
    /// and a Retry starts with no share.
    private(set) var readShare = LatestStream<Double>.pictureReadShare()
    @ObservationIgnored
    private var readShareFed = false
    /// What the store last answered, and for which image. A load of another
    /// image writes nothing here until the store answers, so the stage, which
    /// reads it, runs no body before it has something else to show.
    private var answer: Answer?

    private struct Answer {
        let image: ImageContent
        var phase: Phase
    }

    /// How the load of `content` stands.
    var phase: Phase {
        content.map { phase(for: $0) } ?? .loading
    }

    /// Moves with each load and each close, so a load that was replaced
    /// changes nothing when its work comes back.
    @ObservationIgnored
    private var generation = 0

    /// Load `image` from `images`, decoded for `slot`, then read it for Live
    /// Text. Replaces any load before it; a picture of the same image stays
    /// until the store answers this one. A failure that is a bug goes to
    /// `bugReporter`. The store's request counts through `ask`.
    func load(
        _ image: ImageContent,
        from images: ImageStore,
        slot: ImageSlot,
        ask: ImageAsk,
        bugReporter: BugReports
    ) async {
        let current = restart(showing: image)
        let feed = followRead(
            of: image,
            from: images,
            slot: slot,
            bugReporter: bugReporter
        )
        await images.presentImage(
            image,
            slot: slot,
            turn: ImageTurn(.focused),
            ask: ask
        ) { [self] result in
            guard generation == current,
                let outcome = Self.outcome(
                    result,
                    of: image,
                    bugReporter: bugReporter
                )
            else { return }
            // The store can answer with the picture the stage already shows,
            // which keeps the Live Text read from it.
            if case .decoded(let answered) = outcome,
                answered === phase(for: image).image
            {
                return
            }
            answer = Answer(image: image, phase: outcome)
        }
        if let feed {
            feed.cancel()
            if isCurrent(current) {
                replaceReadShare()
            }
        }
        guard isCurrent(current), case .decoded(let decoded) = phase else {
            return
        }
        let analysis = await readText(of: decoded)
        guard isCurrent(current) else { return }
        answer = Answer(image: image, phase: .analysed(decoded, analysis))
    }

    /// Fill `readShare` while core reads `image`; nil when core reads
    /// nothing for it, as for a picture the store has decoded.
    private func followRead(
        of image: ImageContent,
        from images: ImageStore,
        slot: ImageSlot,
        bugReporter: BugReports
    ) -> LatestFeed? {
        guard images.cachedImage(image, slot: slot) == nil else { return nil }
        // A load that this one replaces fed the stream and had no answer.
        if readShareFed {
            replaceReadShare()
        }
        let feed = images.followRead(
            of: image,
            slot: slot,
            into: readShare,
            bugReporter: bugReporter
        )
        readShareFed = feed != nil
        return feed
    }

    private func replaceReadShare() {
        readShare = LatestStream<Double>.pictureReadShare()
        readShareFed = false
    }

    /// The phase the store's answer gives the lightbox, if the load ran.
    private static func outcome(
        _ result: Result<DecodedImage?, any Error>,
        of image: ImageContent,
        bugReporter: BugReports
    ) -> Phase? {
        switch result {
        case .success(let decoded?):
            return .decoded(decoded)
        case .success(nil):
            logger.warning("No bytes for lightbox image \(image.description)")
            return .failed(.noBytes)
        case .failure(is CancellationError):
            return nil
        case .failure(is ImageLoader.DecodeError):
            // The bytes are not an image this Mac decodes: reading them again
            // gets the same bytes.
            logger.warning(
                "Lightbox image \(image.description) did not decode"
            )
            return .failed(.undecodable)
        case .failure(let error):
            logger.warning(
                "Failed to load lightbox image \(image.description): \(error)"
            )
            return .failed(
                LightboxFailure(
                    of: error,
                    operation: "load a lightbox image",
                    bugReporter: bugReporter
                )
            )
        }
    }

    /// Live Text's reading of the decoded `image`, or nil when the read
    /// failed or was cancelled.
    private func readText(of image: DecodedImage) async -> ImageAnalysis? {
        await textReader.read(image.bitmap)
    }

    /// The lightbox closed: nothing shown, and no load still running
    /// changes that.
    func close() {
        restart(showing: nil)
    }

    @discardableResult
    private func restart(showing next: ImageContent?) -> Int {
        generation += 1
        if let next {
            // A Retry shows the ring in place of the failure it retries.
            if answer?.image == next, case .failed? = answer?.phase {
                answer?.phase = .loading
            }
        }
        else {
            answer = nil
        }
        content = next
        return generation
    }

    private func isCurrent(_ load: Int) -> Bool {
        load == generation && !Task.isCancelled
    }
}

extension LightboxImageLoad {
    /// How the load of `image` stands: loading until the store answers for
    /// it.
    func phase(for image: ImageContent) -> Phase {
        guard let answer, answer.image == image else { return .loading }
        return answer.phase
    }
}

extension LightboxImageLoad.Phase {
    /// The image decoded to fit the stage, once there is one.
    var image: DecodedImage? {
        switch self {
        case .decoded(let image), .analysed(let image, _): image
        case .loading, .failed: nil
        }
    }

    var analysis: ImageAnalysis? {
        if case .analysed(_, let analysis) = self {
            analysis
        }
        else {
            nil
        }
    }
}
