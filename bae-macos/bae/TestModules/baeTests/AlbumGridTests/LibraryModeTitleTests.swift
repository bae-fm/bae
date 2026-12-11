import AppKit
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import baeTestSupport

/// The heading's words draw in a view that SwiftUI makes for each copy of
/// the label, as the view-name button builds its label once for the button
/// and once for its accessibility menu.
@MainActor
@Suite("Library mode title")
struct LibraryModeTitleTests {
    @Test("each copy of the label draws the words in a view of its own")
    func eachCopyHasItsOwnView() async throws {
        let words = LibraryModeTitleWords()
        let host = NSHostingView(
            rootView: VStack {
                LibraryModeTitle(words: words, name: "Albums")
                    .frame(width: 160, height: 40)
                LibraryModeTitle(words: words, name: "Albums")
                    .frame(width: 160, height: 40)
            }
        )
        host.frame = CGRect(x: 0, y: 0, width: 200, height: 100)
        try await SnapshotTestSupport.settle(host)
        let views = SnapshotTestSupport.descendants(of: host)
            .compactMap { $0 as? LibraryModeTitleView }
        #expect(Set(views.map(ObjectIdentifier.init)).count == 2)
        #expect(views.allSatisfy { $0.words === words })
    }
}
