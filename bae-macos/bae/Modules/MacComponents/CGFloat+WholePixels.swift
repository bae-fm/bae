import CoreGraphics

extension CGFloat {
    /// The value rounded by `rule` to whole pixels of a screen with `scale`
    /// pixels per point; the value as it is with no screen (nil), which has
    /// no pixels to round to.
    public func inWholePixels(
        at scale: CGFloat?,
        _ rule: FloatingPointRoundingRule = .toNearestOrAwayFromZero
    ) -> CGFloat {
        guard let scale else { return self }
        return (self * scale).rounded(rule) / scale
    }
}
