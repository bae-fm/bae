import AppKit
import ApplicationServices
import BaeKit
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import BaeKitViews
@testable import LibraryKit
@testable import LibraryScreen
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person switches the Library between its views, scrolls them and works
/// the heading over them, in a window of the running app. The switches run
/// over a library of eighty artists and eighty composers: the artists list
/// returns at the offset it was left at, with the heading collapsed as that
/// offset collapses it, and the composers list, opened for the first time,
/// starts at its top with the heading expanded.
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
        host.firstDescendant(ofType: MacLibraryHeading.self)?.collapse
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

    /// Shows the artists list at its top and scrolls it down until the
    /// heading has collapsed; returns where its clip view stands.
    private func scrollArtists(
        in window: NSWindow,
        app: FakeApp,
        host: NSView
    ) async throws -> Double {
        try await show(
            .artists,
            in: window,
            app: app,
            reading: Self.artistsByName
        )
        let first = try await shownList(in: host)
        try await expectHeading(0, in: host, "at the artists' top")
        first.contentView.scroll(to: NSPoint(x: 0, y: 500))
        first.reflectScrolledClipView(first.contentView)
        try await expectHeading(1, in: host, "scrolled")
        return first.contentView.bounds.origin.y
    }

    @Test(
        "The artists list returns at its offset and the composers list opens at its top"
    )
    func listsKeepTheirScroll() async throws {
        try await open(Self.library()) { app, window, host, counter in
            let session = app.service.mainAppMenuTarget.libraryBrowseSession
            let left = try await scrollArtists(in: window, app: app, host: host)
            // Where the clip view stands, which the list returns to; the
            // offset the session keeps adds the list's top inset.
            let kept = session.artistsScroll.offset
            #expect(left > 400, "the artists list stands at \(left)")
            #expect(kept >= left, "the artists list kept \(kept)")

            // Albums and back.
            try await show(
                .albums,
                in: window,
                app: app,
                counting: (.showAlbumsAfterArtistScroll, counter)
            )
            try await Wait.untilLaidOut(host) {
                host.firstDescendant(ofType: AlbumGridNSScrollView.self) != nil
            }
            try await show(
                .artists,
                in: window,
                app: app,
                counting: (.returnToArtistsFromAlbums, counter)
            )
            let again = try await shownList(in: host)
            try await expectOffset(left, of: again, "after Albums")
            try await expectHeading(1, in: host, "after Albums")

            // Composers, opened for the first time: at their top, with the
            // heading expanded.
            try await show(
                .composers,
                in: window,
                app: app,
                reading: Self.composersByName,
                counting: (.showComposersAfterArtistScroll, counter)
            )
            let composers = try await shownList(in: host)
            try await expectHeading(0, in: host, "over the composers")
            #expect(composers.contentView.bounds.origin.y < 1)
            #expect(session.composersScroll.offset == 0)

            // Artists again: the heading collapses as the kept offset does.
            try await show(
                .artists,
                in: window,
                app: app,
                counting: (.returnToArtistsFromComposers, counter)
            )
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
            app,
            window,
            host,
            counter in
            _ = try await scrollArtists(in: window, app: app, host: host)
            let interaction: baeWorkBudgets.Interaction =
                read == .empty ? .showEmptyComposers : .showUnreadableComposers
            try await show(
                .composers,
                in: window,
                app: app,
                reading: Self.composersByName,
                counting: (interaction, counter)
            )
            try await expectHeading(0, in: host, "over the composers")
            try expectNotice(
                read == .empty
                    ? "No composer credits in your library"
                    : "Could not read your library",
                in: window
            )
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
            app,
            window,
            host,
            counter in
            _ = try await scrollArtists(in: window, app: app, host: host)
            let interaction: baeWorkBudgets.Interaction =
                read == .empty ? .showEmptyAlbums : .showUnreadableAlbums
            try await show(
                .albums,
                in: window,
                app: app,
                counting: (interaction, counter)
            )
            try await expectHeading(0, in: host, "over the albums")
            try expectNotice(
                read == .empty ? "No albums" : "Could not read your library",
                in: window
            )
        }
    }

    /// The heading over the artists list reads the list's clip view in its
    /// own layout pass, so a scroll through the collapse reaches no SwiftUI
    /// view: SwiftUI gives the heading no new input.
    @Test("A scroll of a list through the collapse gives the heading no input")
    func scrollGivesTheHeadingNoInput() async throws {
        let recorder = MotionRecorder()
        try await open(Self.library(), recorder: recorder) {
            app,
            window,
            host,
            _ in
            try await show(
                .artists,
                in: window,
                app: app,
                reading: Self.artistsByName
            )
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

extension LibraryModeScrollTests {
    @Test("A collapsed heading stays where it is while the albums scroll on")
    func aCollapsedHeadingStaysWhereItIs() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await collapseHeading(run)
            let collapsed = try #require(run.recording.passes().last)
            let heading = try #require(collapsed.heading)

            let over = try await run.overBudget(
                .scrollAlbumGrid,
                settling: "the grid to have scrolled on",
                until: {
                    (run.recording.passes().last?.offset ?? 0)
                        > collapsed.offset
                }
            ) {
                try await run.scroll(by: 100)
            }

            let after = try #require(run.recording.passes().last?.heading)
            #expect(after == heading)
            #expect(headingCollapse(in: try content(of: run)) == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The controls share the view's name's baseline and reach lower than the
    /// name, and the collapsed heading still keeps its bottom padding under
    /// them.
    @Test("The collapsed heading keeps its padding under its controls")
    func theCollapsedHeadingsRowGrowsToHoldItsLoweredControls() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await run.checkBudget(.scrollAlbumGrid) {
                try await collapseHeading(run)
            }

            let heading = try #require(
                try content(of: run)
                    .firstDescendant(ofType: MacLibraryHeading.self)
            )
            let controls = try #require(
                heading.firstDescendant(
                    ofType: ResizeReportingHostingView.self
                )
            )
            let below =
                heading.bounds.maxY
                - heading.convert(controls.bounds, from: controls).maxY
            // Layout rounds to whole pixels, so the space under the controls
            // is off by less than a point.
            #expect(
                abs(below - ThemeSpace.group) < 1,
                "\(below) points are under the controls"
            )
        }
    }

    @Test("Retry under Could not read your library shows the albums")
    func aFailedReadOfTheAlbumsIsRetriedInItsPlace() async throws {
        let failure = Recorded<BridgeError?>(
            .Diagnostic(
                category: .databaseBusy,
                detail: "The library file is busy."
            )
        )
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                browseFailure: { _ in failure.value }
            ),
            minimumCardRows: 0
        ) { run in
            #expect(try run.lists("Could not read your library"))
            let reads = run.calls("subscribeListView").count
            failure.change { $0 = nil }

            let over = try await run.overBudget(
                .retryFailedAlbums,
                settling: "the albums to show",
                until: { run.recording.cardRows().count >= 2 }
            ) {
                try run.press("Retry")
            }

            #expect(run.calls("subscribeListView").count == reads + 1)
            #expect(run.recording.card("Album 39") != nil)
            #expect(try !run.lists("Could not read your library"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The view's name says its menu is closed once Escape closes it")
    func theViewsNameSaysItsMenuClosed() async throws {
        try await GridLibraryFixture.openLibrary(showing: .albums) { run in
            let heading = try run.middle(of: "Albums", as: .popUpButton)
            // The menu takes the Mac's key focus, so it opens and closes in
            // a key focus scope.
            try await run.withKeyFocus {
                try run.click(at: heading)
                try await run.settled("the view's menu to open") {
                    OpenMenu.lines() != nil
                }
                #expect(try viewMenuExpanded(run) == true)

                let over = try await run.overBudget(
                    .closeViewMenu,
                    settling: "the view's menu to close",
                    until: { OpenMenu.lines() == nil }
                ) {
                    try run.key(.escape)
                }

                #expect(try viewMenuExpanded(run) == false)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Whether the accessibility API says that the menu of the view's name,
    /// *Albums*, is open; nil when it says nothing of the menu.
    private func viewMenuExpanded(_ run: HarnessWindow) throws -> Bool? {
        let buttons = try AccessibilityTree.elements(
            of: run.window,
            roles: [NSAccessibility.Role.popUpButton.rawValue],
            subject: run.subject
        )
        func read(_ element: AXUIElement, _ attribute: String) -> CFTypeRef? {
            var value: CFTypeRef?
            AXUIElementCopyAttributeValue(
                element,
                attribute as CFString,
                &value
            )
            return value
        }
        let button = try #require(
            buttons.first { element in
                [kAXTitleAttribute, kAXDescriptionAttribute]
                    .contains { read(element, $0) as? String == "Albums" }
            },
            "the window has no button that names the Albums view"
        )
        return read(button, kAXExpandedAttribute) as? Bool
    }

    /// Scrolls the album grid until the heading has collapsed.
    private func collapseHeading(_ run: GridWindow) async throws {
        try await run.scroll(by: 300)
        try await run.settled("the heading to collapse") {
            headingCollapse(in: try content(of: run)) == 1
        }
    }

    private func content(of run: HarnessWindow) throws -> NSView {
        try #require(run.window.contentView)
    }

    /// Hosts the Library over the app's service, with a test-owned fake
    /// and a recorder when the test counts heading input, and runs `body`
    /// once the Library has settled with the app active. Each case's steps
    /// open the heading's pop-up menu and count in the active app, with only
    /// waits for layout between them, so one key focus scope covers them.
    /// The window is borderless and never becomes key.
    private func open(
        _ library: FakeAppHandle,
        recorder: MotionRecorder? = nil,
        _ body: (FakeApp, NSWindow, NSView, ViewWorkCounter) async throws ->
            Void
    ) async throws {
        try await GridHost.alone {
            try await FakeApp.with(handle: library) { app in
                app.service.mainAppMenuTarget.uiStore.navigateToLibraryRoot()
                let counter = recorder?.viewWork ?? ViewWorkCounter()
                let view = LibraryView()
                    .hostedAsMainContent()
                    .layerEnvironment { content in
                        app.service.installEnvironment(content)
                            .environment(\.motionRecorder, recorder)
                            .environment(\.viewWorkCounter, counter)
                    }
                try await SnapshotTestSupport.withHostedWindow(
                    view,
                    size: Self.size
                ) {
                    window,
                    host in
                    try await Wait.untilSettled(window: window, fake: app.line)
                    try await KeyFocusScope.run(
                        window,
                        makesKey: false,
                        settle: {
                            try await Wait.untilSettled(
                                window: window,
                                fake: app.line
                            ) { !NSApp.isActive }
                        }
                    ) {
                        try await body(app, window, host, counter)
                    }
                }
            }
        }
    }
}
