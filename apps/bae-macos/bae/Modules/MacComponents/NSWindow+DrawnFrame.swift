import AppKit

/// A layer that no conversion can place in its window.
public struct UnplacedLayer: Error, CustomStringConvertible {
    public let description: String
}

extension NSWindow {
    /// Where the screen draws `layer` now, in the window's coordinates: its
    /// presentation bounds, converted through each presentation above it up to
    /// the window's content layer, which a motion can hold away from the
    /// layer's frame. Nil for a layer that the window has not displayed yet,
    /// which has no presentation and is not on screen.
    public func drawnFrame(of layer: CALayer) throws(UnplacedLayer)
        -> CGRect?
    {
        guard let content = contentView else {
            throw UnplacedLayer(description: "the window has no content view")
        }
        guard let contentLayer = content.layer,
            var at = layer.presentation()
        else { return nil }
        var rect = at.bounds
        while at.model() !== contentLayer {
            guard let above = at.superlayer else {
                throw UnplacedLayer(
                    description:
                        "the presentation of \(layer) lies under no window content layer"
                )
            }
            rect = at.convert(rect, to: above)
            at = above
        }
        return content.convert(rect, to: nil)
    }
}
