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
        func find(_ view: NSView) -> NSScrollView? {
            if let found = view as? NSScrollView { return found }
            return view.subviews.lazy.compactMap(find).first
        }
        return try #require(find(host))
    }

    @Test("a list built again draws at its kept offset and the heading follows")
    func returnsAtTheKeptOffset() async throws {
        let t0 = ContinuousClock.now
        func lap(_ what: String) {
            print("KEPTLAP \(what) \(ContinuousClock.now - t0)")
        }
        let list = try await list()
        lap("list")
        let kept = KeptScroll()
        let heading = HeaderCollapse()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, heading: heading),
            size: Self.size
        ) { _, host in
            lap("opened")
            try await SnapshotTestSupport.settle(host)
            lap("settled")
            let scroll = try scrollView(in: host)
            scroll.contentView.scroll(to: NSPoint(x: 0, y: 500))
            scroll.reflectScrolledClipView(scroll.contentView)
            try await Wait.until("the list to keep its scroll") {
                kept.offset > 400
            }
            lap("kept")
            #expect(heading.progress == 1)
        }
        lap("closed")
        // The heading left by the list that went out of view is another's.
        let other = HeaderCollapse()
        try await SnapshotTestSupport.withHostedWindow(
            browse(list, kept: kept, heading: other),
            size: Self.size
        ) { _, host in
            try await Wait.until("the heading to match the kept scroll") {
                other.progress == 1
            }
            lap("heading matched")
            let scroll = try scrollView(in: host)
            try await Wait.until("the list to draw at its kept offset") {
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
