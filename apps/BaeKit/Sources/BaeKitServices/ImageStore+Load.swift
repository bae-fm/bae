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
