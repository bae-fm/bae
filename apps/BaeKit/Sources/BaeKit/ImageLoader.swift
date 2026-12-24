import BaeBridge
import CoreGraphics
import Foundation
import ImageIO

#if canImport(AppKit)
    import AppKit

    /// The platform's image type: `NSImage` on macOS, `UIImage` on iOS. Decode
    /// is identical on both (ImageIO / CoreGraphics); only the final wrapper
    /// differs.
    public typealias PlatformImage = NSImage
#elseif canImport(UIKit)
    import UIKit

    public typealias PlatformImage = UIImage
#endif

/// An image a decode made, beside the bitmap it was made from, so no reader
/// meets a decoded image that draws no bitmap.
public final class DecodedImage: @unchecked Sendable {
    /// The platform image to draw.
    public let image: PlatformImage
    /// The bitmap `image` was made from.
    public let bitmap: CGImage

    public init(image: PlatformImage, bitmap: CGImage) {
        self.image = image
        self.bitmap = bitmap
    }
}

public enum ImageLoader {
    public struct DecodeError: Error {}

    /// Decodes the image in `data`, bytes already in memory (core reads files
    /// and hands over what the slot needs), by the IDCT thumbnail path, until
    /// the side `slot` bounds is at most its size in pixels: the shorter side
    /// of a picture the slot crops, the longer side of one it shows whole. A
    /// picture is never decoded above its own size.
    /// The decode runs on `queue`, never on Swift's cooperative pool, and
    /// produces an image backed by an already-decoded CGImage. Throws
    /// `CancellationError` if the surrounding task is cancelled, or
    /// `admission` says not to start, before the decode starts, or
    /// `DecodeError` if the bytes can't be decoded. A decode that has started
    /// is not interrupted: its image is returned even to a cancelled caller.
    public static func load(
        data: Data,
        slot: ImageSlot,
        queue: ImageDecodeQueue,
        admission: DecodeAdmission
    ) async throws -> DecodedImage {
        let decoded = try await queue.run(admission) {
            thumbnail(of: data, slot: slot)
        }
        guard let decoded else {
            throw DecodeError()
        }
        return decoded
    }

    /// Decodes the image in `data` at its own resolution, eagerly, for a
    /// viewer that draws it itself: a tile core cut, at most 512 pixels on a
    /// side. Throws as `load` does.
    public static func loadTile(
        data: Data,
        queue: ImageDecodeQueue
    ) async throws -> CGImage {
        // A viewer reads tiles of the picture the person zoomed into.
        let focused = DecodeAdmission(turn: { .focused })
        let decoded = try await queue.run(focused) {
            CGImageSourceCreateWithData(data as CFData, nil)
                .flatMap {
                    // ShouldCacheImmediately forces the bytes-to-bitmap step to
                    // run on the decode queue's thread instead of the first draw.
                    CGImageSourceCreateImageAtIndex(
                        $0,
                        0,
                        [kCGImageSourceShouldCacheImmediately: true]
                            as CFDictionary
                    )
                }
        }
        guard let decoded else {
            throw DecodeError()
        }
        return decoded
    }
}

/// The maximum pixel size, which bounds the longer side, of the decode of
/// `source` for `slot`; nil when ImageIO can't read the picture's size.
private func maximumPixelSize(
    of source: CGImageSource,
    for slot: ImageSlot
) -> Int? {
    switch slot.fit {
    case .contain:
        return slot.pixels
    case .cover:
        guard
            let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil)
                as? [CFString: Any],
            let width = properties[kCGImagePropertyPixelWidth] as? Int,
            let height = properties[kCGImagePropertyPixelHeight] as? Int,
            width > 0, height > 0
        else {
            return nil
        }
        let shorter = min(width, height)
        let longer = max(width, height)
        // Rounded up, so the shorter side does not fall a pixel short.
        return min((slot.pixels * longer + shorter - 1) / shorter, longer)
    }
}

/// Decodes `data` for `slot`, on the calling thread; nil when the bytes
/// can't be decoded.
private func thumbnail(
    of data: Data,
    slot: ImageSlot
) -> DecodedImage? {
    guard let source = CGImageSourceCreateWithData(data as CFData, nil),
        let maximum = maximumPixelSize(of: source, for: slot)
    else {
        return nil
    }
    // ShouldCacheImmediately forces the bytes-to-bitmap step to run on the
    // decode queue's thread instead of being deferred until first draw on
    // the main thread.
    let options: [CFString: Any] = [
        kCGImageSourceThumbnailMaxPixelSize: maximum,
        kCGImageSourceCreateThumbnailFromImageAlways: true,
        kCGImageSourceCreateThumbnailWithTransform: true,
        kCGImageSourceShouldCacheImmediately: true,
    ]
    guard
        let cg = CGImageSourceCreateThumbnailAtIndex(
            source,
            0,
            options as CFDictionary
        )
    else {
        return nil
    }
    // The platform image's point size is the pixel size divided by the
    // slot's `displayScale`.
    let displayScale = slot.displayScale
    #if canImport(AppKit)
        return DecodedImage(
            image: NSImage(
                cgImage: cg,
                size: NSSize(
                    width: CGFloat(cg.width) / displayScale,
                    height: CGFloat(cg.height) / displayScale
                )
            ),
            bitmap: cg
        )
    #elseif canImport(UIKit)
        // Orientation is `.up`: the thumbnail decode already applied any EXIF
        // transform.
        return DecodedImage(
            image: UIImage(cgImage: cg, scale: displayScale, orientation: .up),
            bitmap: cg
        )
    #endif
}
