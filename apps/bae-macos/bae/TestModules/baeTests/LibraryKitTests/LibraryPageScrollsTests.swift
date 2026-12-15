import AppKit
import Testing

@testable import MacServices
@testable import PageHeading

/// The heading over the Library's page follows the page's scroll views: the
/// one the person moved last leads, a view's list leads as it appears, a pane
/// beside it leads once it moves, and with none the heading is expanded.
@MainActor
@Suite("LibraryPageScrolls")
struct LibraryPageScrollsTests {
    /// A scroll view of 200 points over 2,000 points of content, scrolled
    /// `offset` points from its top.
    private func scrollView(at offset: CGFloat) -> PageScroll {
        let view = NSScrollView(
            frame: CGRect(x: 0, y: 0, width: 300, height: 200)
        )
        let document = FlippedDocument(
            frame: CGRect(x: 0, y: 0, width: 300, height: 2_000)
        )
        view.documentView = document
        view.contentView.scroll(to: NSPoint(x: 0, y: offset))
        return PageScroll(view: view, document: document)
    }

    @Test("with no scroll view, the heading is expanded")
    func noScrollExpands() {
        let scrolls = LibraryPageScrolls()
        #expect(scrolls.collapse == 0)
        let list = scrollView(at: 800)
        scrolls.appeared(list, leads: true)
        #expect(scrolls.collapse == 1)
        scrolls.disappeared(list.view)
        #expect(scrolls.collapse == 0)
    }

    @Test("the collapse follows where the leading scroll view stands")
    func followsTheLeader() {
        let scrolls = LibraryPageScrolls()
        let list = scrollView(at: 0)
        scrolls.appeared(list, leads: true)
        list.view.contentView.scroll(to: NSPoint(x: 0, y: 16))
        #expect(scrolls.collapse == 0.25)
    }

    @Test("a list that appears at its kept offset leads at once")
    func keptListLeads() {
        let scrolls = LibraryPageScrolls()
        let composers = scrollView(at: 0)
        scrolls.appeared(composers, leads: true)
        let artists = scrollView(at: 300)
        scrolls.appeared(artists, leads: true)
        #expect(scrolls.collapse == 1)
    }

    @Test("a pane that appears beside the list leads once it moves")
    func paneLeadsOnceMoved() {
        let scrolls = LibraryPageScrolls()
        let list = scrollView(at: 800)
        scrolls.appeared(list, leads: true)
        let detail = scrollView(at: 0)
        scrolls.appeared(detail, leads: false)
        #expect(scrolls.collapse == 1)
        scrolls.moved(detail)
        #expect(scrolls.collapse == 0)
        scrolls.moved(list)
        #expect(scrolls.collapse == 1)
    }

    @Test("when the leading scroll view leaves, the one before it leads")
    func leaderLeaves() {
        let scrolls = LibraryPageScrolls()
        let list = scrollView(at: 800)
        scrolls.appeared(list, leads: true)
        let detail = scrollView(at: 0)
        scrolls.appeared(detail, leads: false)
        scrolls.moved(detail)
        scrolls.disappeared(detail.view)
        #expect(scrolls.collapse == 1)
    }

    @Test("overscroll past either end is not scrolling")
    func overscrollIsClamped() {
        let list = scrollView(at: 0)
        list.view.contentView.setBoundsOrigin(NSPoint(x: 0, y: -40))
        #expect(list.offset == 0)
        list.view.contentView.setBoundsOrigin(NSPoint(x: 0, y: 2_100))
        #expect(list.offset == 1_800)
    }

    @Test("each list keeps its own offset")
    func eachListKeepsItsOffset() {
        let artists = KeptScroll()
        let composers = KeptScroll()
        artists.scrolled(to: 300)
        #expect(composers.offset == 0)
        #expect(artists.offset == 300)
    }

    /// Content laid out from its top, as SwiftUI's scroll views lay it out.
    private final class FlippedDocument: NSView {
        override var isFlipped: Bool { true }
    }
}
