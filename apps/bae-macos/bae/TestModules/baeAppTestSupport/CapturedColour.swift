import AppKit
import Testing

/// A colour as a capture of a window records it, for a test of a look that
/// the accessibility tree says nothing of.
public struct CapturedColour {
    private let wanted: NSColor

    /// `colour` as it resolves in the appearance of `window`.
    @MainActor
    public init(_ colour: NSColor, in window: NSWindow) throws {
        var resolved: NSColor?
        window.effectiveAppearance.performAsCurrentDrawingAppearance {
            resolved = colour.usingColorSpace(.sRGB)
        }
        wanted = try #require(resolved)
    }

    /// Whether the pixel at `x` and `y` of `bitmap` has the colour.
    public func isAt(x: Int, y: Int, of bitmap: NSBitmapImageRep) throws
        -> Bool
    {
        let drawn = try #require(
            bitmap.colorAt(x: x, y: y)?.usingColorSpace(.sRGB)
        )
        // The capture's colour profile moves each part of a colour by less
        // than 0.1.
        return abs(drawn.redComponent - wanted.redComponent) < 0.1
            && abs(drawn.greenComponent - wanted.greenComponent) < 0.1
            && abs(drawn.blueComponent - wanted.blueComponent) < 0.1
    }

    /// Whether a pixel of `bitmap` has the colour.
    public func isIn(_ bitmap: NSBitmapImageRep) throws -> Bool {
        try (0..<bitmap.pixelsHigh)
            .contains { y in
                try (0..<bitmap.pixelsWide)
                    .contains { x in try isAt(x: x, y: y, of: bitmap) }
            }
    }
}
