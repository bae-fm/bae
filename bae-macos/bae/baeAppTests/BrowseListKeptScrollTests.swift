import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// A browse list that the person scrolled keeps its offset in what the
/// session gives it, and the list built again draws at that offset and tells
/// the heading's collapse of it as it appears; a list with nothing kept
/// starts at its top and expands the heading.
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
        heading: HeaderCollapse
    ) -> some View {
        BrowseList(list: list, kept: kept) { index in
            Text("Row \(index)").frame(height: 30)
        }
        .environment(heading)
        .frame(width: Self.size.width, height: Self.size.height)
    }

    private func scrollView(in host: NSView) throws -> NSScrollView {
        try #require(host.firstDescendant(ofType: NSScrollView.self))
    }

    @Test("a list built again draws at its kept offset and the heading follows")
    func returnsAtTheKeptOffset() async throws {
        let list = try await list()
        let kept = KeptScroll()
        let heading = HeaderCollapse()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, heading: heading),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let scroll = try scrollView(in: host)
            scroll.contentView.scroll(to: NSPoint(x: 0, y: 500))
            scroll.reflectScrolledClipView(scroll.contentView)
            // SwiftUI reads the scroll geometry in the next layout and
            // display pass.
            host.layoutSubtreeIfNeeded()
            host.displayIfNeeded()
            // The heading follows the offset in the call that keeps it.
            try await Wait.until("the list to keep its scroll") {
                heading.progress == 1
            }
            #expect(kept.offset > 400)
            #expect(heading.progress == 1)
        }
        // The heading left by the list that went out of view is another's.
        let other = HeaderCollapse()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, heading: other),
            size: Self.size
        ) { _, host in
            try await Wait.until("the heading to match the kept scroll") {
                other.progress == 1
            }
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
        let heading = HeaderCollapse()
        heading.reportScroll(offset: 800)
        let kept = KeptScroll()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, heading: heading),
            size: Self.size
        ) { _, host in
            try await Wait.until("the heading to match the list's top") {
                heading.progress == 0
            }
            try await SnapshotTestSupport.settle(host)
            #expect(try scrollView(in: host).contentView.bounds.origin.y < 1)
            #expect(kept.offset == 0)
        }
        list.cancel()
    }
}
