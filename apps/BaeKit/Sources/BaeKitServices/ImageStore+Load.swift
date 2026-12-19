import BaeKit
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

/// A slot's ask for a picture. A slot takes it as it decides to load, before
/// the task that loads runs, and the store counts the picture as unanswered
/// from then until the slot lets go of the ask, so a screenshot that waits for
/// the art it shows waits for a load whose task has not started.
public final class ImageAsk: Sendable {
    private let store: ImageStore

    fileprivate init(_ store: ImageStore) {
        self.store = store
        #if DEBUG
            store.asked.change(by: 1)
        #endif
    }

    deinit {
        #if DEBUG
            store.asked.change(by: -1)
        #endif
    }

    /// The store's `load(_:pointSize:displayScale:)` of `content`.
    public func load(
        _ content: ImageContent,
        pointSize: CGFloat,
        displayScale: CGFloat
    ) async -> ImageLoad? {
        await store.load(
            content,
            pointSize: pointSize,
            displayScale: displayScale
        )
    }
}

extension ImageStore {
    /// An ask for a picture, counted as unanswered from now.
    public func ask() -> ImageAsk {
        ImageAsk(self)
    }
}
