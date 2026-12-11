import BaeKit
import SwiftUI

/// The size cover browsers take in a modal, kept inside the window, including
/// short windows.
public enum CoverGalleryFrame {
    /// The space left around the browser, both sides together.
    private static let margins = 2 * ThemeSpace.section

    /// The browser's size in a window of size `window`.
    public nonisolated static func modalSize(in window: CGSize) -> CGSize {
        CGSize(
            width: min(1_100, max(0, window.width - margins)),
            height: min(820, max(0, window.height - margins))
        )
    }
}
