import SwiftUI

extension LayoutDirection {
    /// The place in a view `width` wide of `frame`, whose x counts from the
    /// view's leading edge. An AppKit view that sets its subviews' frames
    /// places them with this, because AppKit counts x from the left in each
    /// direction. The function is its own inverse, so it also gives a frame
    /// in the view an x that counts from the leading edge.
    public func placed(_ frame: CGRect, inWidth width: CGFloat) -> CGRect {
        guard self == .rightToLeft else { return frame }
        return CGRect(
            x: width - frame.maxX,
            y: frame.minY,
            width: frame.width,
            height: frame.height
        )
    }
}
