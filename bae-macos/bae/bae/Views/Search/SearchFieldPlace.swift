import SwiftUI

/// Where the title bar's search field is, measured from the window's
/// trailing edge, so that a change of the window's width leaves it as it is:
/// the dropdown hangs under the field and reads no width of the window.
struct SearchFieldPlace: Equatable {
    /// The distance from the field's trailing edge to the window's.
    let trailingInset: CGFloat
    /// The field's top, in the title bar.
    let top: CGFloat
    let size: CGSize

    /// The dropdown card's top: its gap under the title bar's bottom.
    var cardTop: CGFloat {
        top + size.height / 2 + MacTitleBar.height / 2 + ThemeSpace.inline
    }
}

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
