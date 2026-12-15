import BaeKit
import SwiftUI

/// The size cover browsers take in a sheet, kept inside the window the sheet
/// hangs from, including short windows.
public enum CoverGalleryFrame {
    /// The space left around the browser, both sides together.
    private static let margins = 2 * ThemeSpace.section

    /// The browser's size on a window of size `window`.
    public nonisolated static func sheetSize(in window: CGSize) -> CGSize {
        CGSize(
            width: min(1_100, max(0, window.width - margins)),
            height: min(820, max(0, window.height - margins))
        )
    }
}
