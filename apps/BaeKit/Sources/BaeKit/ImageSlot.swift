import BaeBridge
import CoreGraphics

/// The box a view draws a picture in: its size in points, the display's pixels
/// for each point, and whether the box crops the picture to fill itself or
/// shows the whole picture.
public struct ImageSlot: Equatable, Sendable {
    public let pointSize: CGFloat
    public let fit: BridgePictureFit
    public let displayScale: CGFloat

    public init(
        pointSize: CGFloat,
        fit: BridgePictureFit,
        displayScale: CGFloat
    ) {
        self.pointSize = pointSize
        self.fit = fit
        self.displayScale = displayScale
    }

    /// The box's size in pixels.
    public var pixels: Int { Int((pointSize * displayScale).rounded()) }

    /// What the box asks core for.
    public var coreSlot: BridgePictureSlot {
        BridgePictureSlot(pixels: UInt32(clamping: pixels), fit: fit)
    }
}
