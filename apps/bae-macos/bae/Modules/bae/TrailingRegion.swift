import BaeKitViews
import SwiftUI

/// A region of a window or a view that ends at its trailing edge.
struct TrailingRegion: Equatable {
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
                x: spaceWidth - width,
                y: top,
                width: width,
                height: height
            ),
            inWidth: spaceWidth
        )
    }
}
