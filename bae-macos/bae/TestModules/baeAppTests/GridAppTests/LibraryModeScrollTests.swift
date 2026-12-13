import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import LibraryKit
@testable import LibraryScreen
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport

/// The person switches the Library between its views, in a window of the
/// running app over a library of eighty artists and eighty composers. The
/// artists list returns at the offset it was left at, with the heading
/// collapsed as that offset collapses it, and the composers list, opened for
/// the first time, starts at its top with the heading expanded.
///
/// A view's own menu switches views with `setLibraryBrowserMode`, which the
/// tests call as the menu's items do.
///
/// Spec, §1, *Browsing*: "Each of the library's views, albums, artists and
/// composers, keeps its own scroll when the person switches views and comes
/// back […] The heading over a view always matches that view's scroll, and is
/// expanded over a view at its top."
@MainActor
@Suite("Switching the Library's views")
struct LibraryModeScrollTests {
    private static let size = NSSize(width: 1200, height: 900)

    /// The scroll view of the artists or composers list: the first scroll
    /// view that is not the album grid's.
    private func listScroll(in host: NSView) -> NSScrollView? {
        func find(_ view: NSView) -> NSScrollView? {
            if let found = view as? NSScrollView,
                !(found is AlbumGridNSScrollView)
            {
                return found
            }
            return view.subviews.lazy.compactMap(find).first
        }
        return find(host)
    }

    /// Waits for the list of the shown view to show its rows, and returns its
    /// scroll view.
    private func shownList(in host: NSView) async throws -> NSScrollView {
        var found: NSScrollView?
        try await Wait.untilLaidOut(host) {
            found = listScroll(in: host)
            return (found?.documentView?.frame.height ?? 0) > 1_500
        }
        return try #require(found)
    }

    /// Waits for the list to stand at `offset`, or for 5 seconds, and says
    /// where it stands: it moves the clip view's bounds, which no frame
    /// shows.
    private func expectOffset(
        _ offset: Double,
        of scroll: NSScrollView,
        _ step: String
    ) async throws {
        let deadline = ContinuousClock.now.advanced(by: .seconds(5))
        let standing = { scroll.contentView.bounds.origin.y }
        try await Wait.until(
            notices: [
                Wait.Notice(
                    NSView.boundsDidChangeNotification,
                    of: scroll.contentView
                ),
                Wait.Notice(deadline: deadline),
            ]
        ) {
            abs(standing() - offset) < 1 || ContinuousClock.now >= deadline
        }
        #expect(
            abs(standing() - offset) < 1,
            "\(step): the list stands at \(standing()), not at \(offset)"
        )
    }

    /// How far the heading over the shown view has collapsed, once the
    /// Library shows it.
    private func headingCollapse(in host: NSView) -> CGFloat? {
        host.firstDescendant(ofType: LibraryHeadingNSView.self)?.collapse
    }

    /// Waits for the heading over the shown view to collapse as far as
    /// `collapse`.
    private func expectHeading(
        _ collapse: CGFloat,
        in host: NSView,
        _ step: String
    ) async throws {
        try await Wait.untilLaidOut(host) {
            headingCollapse(in: host) == collapse
        }
        #expect(
            headingCollapse(in: host) == collapse,
            "\(step): the heading stands at \(String(describing: headingCollapse(in: host)))"
        )
    }

    /// Hosts the Library over `library` as the main window hosts it, with
    /// `recorder` counting the window's work, and runs `body` with its stores
    /// and its tree.
    private func open(
        _ library: Library,
        recorder: MotionRecorder? = nil,
        _ body: (UiStore, LibraryBrowseSession, NSView) async throws -> Void
    ) async throws {
        let uiStore = UiStore()
        let session = LibraryBrowseSession(library: library, uiStore: uiStore)
        session.start()
        let projections = LibraryProjectionStore(library: library)
        // The heading hosts what it shows apart from the Library's tree, so
        // the test's stores reach it as the window's host installs stores.
        let view = LibraryView()
            .hostedAsMainContent()
            .layerEnvironment { content in
                content
                    .environment(library)
                    .environment(uiStore)
                    .environment(session)
                    .environment(projections)
                    .motionRecorder(recorder)
            }
        try await AppHostedWindow.with(view, in: .stores, size: Self.size) {
            _,
            host in
            try await body(uiStore, session, host)
        }
    }

    /// Shows the artists list at its top and scrolls it down until the
    /// heading has collapsed; returns the list and where its clip view
    /// stands.
    private func scrollArtists(
        _ uiStore: UiStore,
        in host: NSView
    ) async throws -> (list: NSScrollView, left: Double) {
        uiStore.setLibraryBrowserMode(.artists)
        let first = try await shownList(in: host)
        try await expectHeading(0, in: host, "at the artists' top")
        first.contentView.scroll(to: NSPoint(x: 0, y: 500))
        first.reflectScrolledClipView(first.contentView)
        try await expectHeading(1, in: host, "scrolled")
        return (first, first.contentView.bounds.origin.y)
    }

    @Test(
        "The artists list returns at its offset and the composers list opens at its top"
    )
    func listsKeepTheirScroll() async throws {
        try await open(Self.library()) { uiStore, session, host in
            let (_, left) = try await scrollArtists(uiStore, in: host)
            // Where the clip view stands, which the list returns to; the
            // offset the session keeps adds the list's top inset.
            let kept = session.artistsScroll.offset
            #expect(left > 400, "the artists list stands at \(left)")
            #expect(kept >= left, "the artists list kept \(kept)")

            // Albums and back.
            uiStore.setLibraryBrowserMode(.albums)
            try await Wait.untilLaidOut(host) {
                host.firstDescendant(ofType: AlbumGridNSScrollView.self) != nil
            }
            uiStore.setLibraryBrowserMode(.artists)
            let again = try await shownList(in: host)
            try await expectOffset(left, of: again, "after Albums")
            try await expectHeading(1, in: host, "after Albums")

            // Composers, opened for the first time: at their top, with the
            // heading expanded.
            uiStore.setLibraryBrowserMode(.composers)
            let composers = try await shownList(in: host)
            try await expectHeading(0, in: host, "over the composers")
            #expect(composers.contentView.bounds.origin.y < 1)
            #expect(session.composersScroll.offset == 0)

            // Artists again: the heading collapses as the kept offset does.
            uiStore.setLibraryBrowserMode(.artists)
            try await expectHeading(1, in: host, "over the artists again")
            let last = try await shownList(in: host)
            try await expectOffset(left, of: last, "after Composers")
        }
    }

    /// A view that shows its empty state or its error is at its top, so the
    /// heading over it is expanded, though the view before it was scrolled.
    @Test(
        "The heading is expanded over a composers view that is empty or unreadable",
        arguments: [ListRead.empty, .unreadable]
    )
    func headingExpandsOverAViewWithNoList(read: ListRead) async throws {
        try await open(Self.library(composers: read)) {
            uiStore,
            _,
            host in
            _ = try await scrollArtists(uiStore, in: host)
            uiStore.setLibraryBrowserMode(.composers)
            try await expectHeading(0, in: host, "over the composers")
        }
    }

    /// The albums view that shows its empty state or its error is at its top
    /// too: the album grid places its own heading, and no grid is there.
    @Test(
        "The heading is expanded over an albums view that is empty or unreadable",
        arguments: [ListRead.empty, .unreadable]
    )
    func headingExpandsOverAlbumsWithNoGrid(read: ListRead) async throws {
        try await open(Self.library(albums: read)) {
            uiStore,
            _,
            host in
            _ = try await scrollArtists(uiStore, in: host)
            uiStore.setLibraryBrowserMode(.albums)
            try await expectHeading(0, in: host, "over the albums")
        }
    }

    /// The heading over the artists list reads the list's clip view in its
    /// own layout pass, so a scroll through the collapse reaches no SwiftUI
    /// view: SwiftUI gives the heading no new input.
    @Test("A scroll of a list through the collapse gives the heading no input")
    func scrollGivesTheHeadingNoInput() async throws {
        let recorder = try MotionRecorder(
            folder: FileManager.default.temporaryDirectory
                .appendingPathComponent(UUID().uuidString)
        )
        try await open(Self.library(), recorder: recorder) {
            uiStore,
            _,
            host in
            uiStore.setLibraryBrowserMode(.artists)
            let list = try await shownList(in: host)
            try await expectHeading(0, in: host, "at the artists' top")
            let inputs = recorder.count(of: .pageHeadingInput)
            // Steps of four points through the collapse, each laid out and
            // drawn at once.
            for step in 1...20 {
                list.contentView.scroll(to: NSPoint(x: 0, y: 4 * step))
                list.reflectScrolledClipView(list.contentView)
                host.layoutSubtreeIfNeeded()
                host.displayIfNeeded()
            }
            try await expectHeading(1, in: host, "after the steps")
            let given = recorder.count(of: .pageHeadingInput) - inputs
            #expect(
                given == 0,
                "SwiftUI gave the heading new input \(given) times while the list scrolled"
            )
        }
    }
}
