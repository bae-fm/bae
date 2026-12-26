import AppKit
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport

/// What a test of the artists or composers list reads.
extension HarnessWindow {
    /// The scroll view of the artists or composers list, which comes before
    /// the page's in the window.
    func browseListScroll() throws -> NSScrollView {
        try #require(
            window.contentView?.firstDescendant(ofType: NSScrollView.self)
        )
    }
}
