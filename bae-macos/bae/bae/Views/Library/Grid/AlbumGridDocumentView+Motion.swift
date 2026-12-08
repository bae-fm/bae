import AppKit
import BaeKit
import SwiftUI
import os.log

let albumGridMotionLogger = Logger.bae("AlbumGridMotion")

extension AlbumGridMetrics {
    /// Where the rows' `frame` stands in the grid's document.
    func documentFrame(_ frame: CGRect) -> CGRect {
        frame.offsetBy(
            dx: LibraryContentContainer.horizontalPadding + leadingInset,
            dy: albumGridRingReach
        )
    }
}
