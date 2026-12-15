import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import MacServices
@testable import PageHeading
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A browse list that the person scrolled keeps its offset in what the
/// session gives it, and the list built again draws at that offset and leads
/// the page's scroll views as it appears, so the heading collapses as that
/// offset does; a list with nothing kept starts at its top and expands the
/// heading.
@MainActor
@Suite("Browse list kept scroll")
struct BrowseListKeptScrollTests {
    private static let size = NSSize(width: 360, height: 400)

    private func list() async throws -> PaginatedList<BridgeAlbum> {
        let rows = (0..<200)
            .map {
                makeBridgeAlbum(
                    id: "row-\($0)",
                    title: "Row \($0)",
                    artistNames: "Artist",
                    primaryReleaseId: "rel-\($0)"
                )
            }
        let list = PaginatedList(
            queries: .fixed(rows, answers: UnansweredCount()),
            onError: { Issue.record("List failed: \($0)") }
        )
        await list.loadInitial()
        try await Wait.until { list.count != nil }
        return list
    }

    private func browse(
        _ list: PaginatedList<BridgeAlbum>,
        kept: KeptScroll,
        scrolls: LibraryPageScrolls
    ) -> some View {
        BrowseList(list: list, kept: kept) { index in
            Text("Row \(index)").frame(height: 30)
        }
        .environment(\.libraryPageScrolls, scrolls)
        .environment(BugReports.recording())
        .frame(width: Self.size.width, height: Self.size.height)
    }

    private func scrollView(in host: NSView) throws -> NSScrollView {
        try #require(host.firstDescendant(ofType: NSScrollView.self))
    }

    @Test("a list built again draws at its kept offset and the heading follows")
    func returnsAtTheKeptOffset() async throws {
        let list = try await list()
        let kept = KeptScroll()
        let scrolls = LibraryPageScrolls()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, scrolls: scrolls),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let scroll = try scrollView(in: host)
            // The clip view tells of its move as it moves.
            scroll.contentView.scroll(to: NSPoint(x: 0, y: 500))
            #expect(kept.offset > 400)
            #expect(scrolls.collapse == 1)
        }
        // The page the list left is another's.
        let other = LibraryPageScrolls()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, scrolls: other),
            size: Self.size
        ) { _, host in
            try await Wait.untilLaidOut(host) { other.collapse == 1 }
            #expect(
                other.collapse == 1,
                "the heading stands at \(other.collapse)"
            )
            let scroll = try scrollView(in: host)
            // The list scrolls to its kept offset by moving the clip view's
            // bounds, which no frame shows.
            try await Wait.until(
                notices: [
                    Wait.Notice(
                        NSView.boundsDidChangeNotification,
                        of: scroll.contentView
                    )
                ]
            ) {
                abs(scroll.contentView.bounds.origin.y - kept.offset) < 1
            }
            #expect(kept.offset > 400)
        }
        list.cancel()
    }

    @Test("a list with nothing kept starts at its top and expands the heading")
    func firstListStartsAtTheTop() async throws {
        let list = try await list()
        let scrolls = LibraryPageScrolls()
        // The view before it, scrolled past the collapse, leads until the
        // list appears.
        let before = NSScrollView(
            frame: CGRect(x: 0, y: 0, width: 300, height: 200)
        )
        let document = NSView(
            frame: CGRect(x: 0, y: 0, width: 300, height: 2_000)
        )
        before.documentView = document
        before.contentView.scroll(to: NSPoint(x: 0, y: 800))
        scrolls.appeared(
            PageScroll(view: before, document: document),
            leads: true
        )
        #expect(scrolls.collapse == 1)
        let kept = KeptScroll()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, scrolls: scrolls),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(try scrollView(in: host).contentView.bounds.origin.y < 1)
            #expect(scrolls.collapse == 0)
            #expect(kept.offset == 0)
        }
        list.cancel()
    }
}
