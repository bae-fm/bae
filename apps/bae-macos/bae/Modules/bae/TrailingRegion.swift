import SwiftUI

/// A region of the window measured from its trailing edge, for events that
/// land inside it.
struct TrailingRegion: Equatable {
    let trailingInset: CGFloat
    let top: CGFloat
    let width: CGFloat
    let height: CGFloat

    /// The region in a window `windowWidth` wide, in its top-left space.
    func rect(inWidth windowWidth: CGFloat) -> CGRect {
        CGRect(
            x: windowWidth - trailingInset - width,
            y: top,
            width: width,
            height: height
        )
    }
}
