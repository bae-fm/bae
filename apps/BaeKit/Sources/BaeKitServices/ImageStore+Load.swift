import BaeKit
import BaeKitStore
import CoreGraphics
import os.log

private let logger = Logger.bae("ImageStore")

/// What a slot's load of a picture came to.
public enum ImageLoad {
    case loaded(DecodedImage)
    /// The store has no bytes for the picture.
    case noBytes
    case failed
}

extension ImageStore {
    /// Load `content` for a slot `pointSize` wide on its longer side: the
    /// decoded copy the store has, else one it reads. Nil when the load was
    /// cancelled. A picture with no bytes and a failed read each leave a
    /// trace in the log.
    public func load(
        _ content: ImageContent,
        pointSize: CGFloat,
        displayScale: CGFloat
    ) async -> ImageLoad? {
        if let cached = cachedImage(
            content,
            pointSize: pointSize,
            displayScale: displayScale
        ) {
            return .loaded(cached)
        }
        do {
            guard
                let image = try await image(
                    content,
                    pointSize: pointSize,
                    displayScale: displayScale
                )
            else {
                logger.warning("No bytes for \(content.description)")
                return .noBytes
            }
            return .loaded(image)
        }
        catch is CancellationError {
            return nil
        }
        catch {
            logger.error(
                "Failed to load \(content.description): \(String(reflecting: error))"
            )
            return .failed
        }
    }
}

/// An ask for a picture, which a debug build counts as unanswered from its
/// making until it goes away. A slot makes one as it decides to load, before
/// the task that loads runs, and keeps it until the load ends, so a
/// screenshot that waits for the art it shows waits for a load whose task has
/// not started.
public final class ImageAsk: Sendable {
    #if DEBUG
        private let counts: [UnansweredCount]
    #endif

    init(counting counts: [UnansweredCount]) {
        #if DEBUG
            self.counts = counts
            for count in counts { count.change(by: 1) }
        #endif
    }

    deinit {
        #if DEBUG
            for count in counts { count.change(by: -1) }
        #endif
    }
}

extension ImageStore {
    /// An ask for a picture, counted as unanswered from now until it goes
    /// away.
    public func ask() -> ImageAsk {
        #if DEBUG
            ImageAsk(counting: [asked] + (unanswered.map { [$0] } ?? []))
        #else
            ImageAsk(counting: [])
        #endif
    }
}
