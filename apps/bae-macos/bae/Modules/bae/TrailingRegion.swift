import BaeKitViews
import SwiftUI

/// A region of a window or a view measured from its trailing edge.
struct TrailingRegion: Equatable {
    let trailingInset: CGFloat
    let top: CGFloat
    let width: CGFloat
    let height: CGFloat

    /// The region in the top-left space of a window or a view `spaceWidth`
    /// wide that reads in `direction`.
    func rect(inWidth spaceWidth: CGFloat, direction: LayoutDirection)
        -> CGRect
    {
        direction.placed(
            CGRect(
                x: spaceWidth - trailingInset - width,
                y: top,
                width: width,
                height: height
            ),
            inWidth: spaceWidth
        )
    }
}
