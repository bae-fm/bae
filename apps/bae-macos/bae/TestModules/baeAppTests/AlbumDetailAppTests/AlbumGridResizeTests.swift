import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Observation
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The grid hosted on its own in a window, beside a panel that SwiftUI springs
/// in and out, so that the grid's width crosses a column count. The grid lays
/// its columns out for the width it has on each frame, as it does when the
/// person resizes the window: the suite holds that column change, not the side
/// pane's motion, which `LibrarySidePaneTests` holds.
///
/// Spec, §2.1, *How the album grid moves*: "When the person resizes the
/// window, the grid changes its columns as the width crosses each column's
/// threshold. [...] the card or detail the grid holds on top stays where it
/// stands on screen, as far as the content allows, so that a width that
/// crosses back puts the same card or detail in the same place again."
@MainActor
@Suite("MacAlbumGrid across a column change", .serialized)
struct AlbumGridResizeTests {
    @Observable
    @MainActor
    final class Stage {
        private(set) var showPanel = false
        /// How far the spring has carried the panel in, as SwiftUI draws
        /// each of its frames: 0 out, 1 in.
        var panelIn = 0.0
        /// Show or hide the panel, and return once its spring is over, the
        /// row on top is drawn from its rows and the grid has come to rest.
        ///
        /// Between the spring's frames the run loop idles with every view
        /// where the last frame left it, so mid-spring the grid reads as at
        /// rest. The spring is over when the value it carries lands on its
        /// end; until then each frame has it short of the end or past it.
        func movePanel(
            show: Bool,
            in hosted: HostedAlbumGrid,
            list: AlbumList,
            slot: AlbumGridCell.Identity
        ) async throws {
            showPanel = show
            let end = show ? 1.0 : 0.0
            try await Wait.until { self.panelIn == end }
            try await comeToRest(
                columns: show ? Self.narrowColumns : Self.wideColumns,
                in: hosted,
                list: list,
                slot: slot
            )
        }

        /// Return once the row holding the album the scenes center on is
        /// drawn from its rows, not placeholders, and the detail under it, if
        /// open, has said where it is.
        ///
        /// A row shows placeholders until the page holding its albums lands,
        /// and the page is asked for from a task each cell starts a few turns
        /// after the layout that made the cell, so a grid with nothing unanswered
        /// and its frames still can be a turn from asking. A placeholder row is
        /// shorter than one of cards, so reading the detail's place before
        /// the rows land reads a place the grid then leaves.
        func comeToRest(
            columns: Int,
            in hosted: HostedAlbumGrid,
            list: AlbumList,
            slot: AlbumGridCell.Identity
        ) async throws {
            let first = Self.centeredPosition / columns * columns
            try await Wait.until {
                (first..<first + columns).allSatisfy { list.row(at: $0) != nil }
            }
            let document = try #require(
                hosted.scrollView?.documentView as? AlbumGridDocumentView
            )
            try await hosted.settle(
                "the grid to place the slot in \(columns) columns"
            ) {
                document.viewport?.metrics.map { Int($0.columns) } == columns
                    && document.builtIds.contains(slot)
            }
        }

        /// Scroll the open detail's top `past` points above the top of the
        /// visible area, by where the detail reports itself, and return once
        /// the grid has come to rest. Does nothing for 0.
        func scrollDetailPast(
            _ past: CGFloat,
            in hosted: HostedAlbumGrid,
            list: AlbumList,
            detail: AlbumGridCell.Identity
        ) async throws {
            guard past > 0 else { return }
            let clip = try #require(hosted.scrollView).contentView
            let detailTop = try AlbumGridResizeTests.slotTop(detail, in: hosted)
            clip.scroll(
                to: NSPoint(x: 0, y: clip.bounds.origin.y + detailTop + past)
            )
            hosted.scrollView?.reflectScrolledClipView(clip)
            try await comeToRest(
                columns: Self.wideColumns,
                in: hosted,
                list: list,
                slot: detail
            )
        }

        /// The position of the album the scenes center on: the one opened,
        /// and the first card of the row at the top of the scenes with none
        /// open.
        static let centeredPosition = 100
        /// The window holds five columns; with the panel beside it, three.
        static let wideColumns = 5
        static let narrowColumns = 3
    }

    /// Hands `report` each value the spring carrying the panel takes, so a
    /// test knows when the spring is over.
    private struct PanelSpring: ViewModifier, Animatable {
        var animatableData: Double
        let report: (Double) -> Void

        func body(content: Content) -> some View {
            content.onChange(of: animatableData) { _, value in
                report(value)
            }
        }
    }

    struct Harness: View {
        let stage: Stage
        let albums: BrowseListSlot<AlbumList, BridgeSortCriterion>
        let first: AlbumGridSource

        /// The grid over `list`, which the window's album slot shows.
        init(stage: Stage, list: AlbumList) {
            self.stage = stage
            first = AlbumGridSource(list: list, sortCriteria: [])
            albums = BrowseListSlot(showing: first)
        }

        var body: some View {
            HStack(spacing: 0) {
                MacAlbumGrid(
                    albums: albums,
                    showing: first,
                    fullWidth: false,
                    selection: AlbumGridSelection(),
                    onPlay: { _ in },
                    onAddToQueue: { _ in },
                    onAddNext: { _ in },
                    onDeleteAlbum: { _ in },
                    expansionContent: { albumId, _ in
                        Text(verbatim: "Detail \(albumId)")
                            .frame(maxWidth: .infinity, minHeight: 240)
                    }
                )
                .hostedAsMainContent()
                .frame(maxWidth: .infinity)
                // The detail of the album open at host time opens at once,
                // so no layout read lands partway through its spring; the
                // panel's spring still moves the grid.
                .transaction {
                    if $0.animation != .spring(SidePaneSpring.spring) {
                        $0.animation = nil
                        $0.disablesAnimations = true
                    }
                }
                .environment(\.albumGridAnimates, false)
                if stage.showPanel {
                    Color.gray.frame(width: 320)
                        .transition(.move(edge: .trailing))
                }
            }
            .modifier(
                PanelSpring(animatableData: stage.showPanel ? 1 : 0) {
                    stage.panelIn = $0
                }
            )
            .animation(.spring(SidePaneSpring.spring), value: stage.showPanel)
        }
    }

    /// An open album's detail, and how far the grid scrolls its top above the
    /// top of the visible area. The grid places the rows it has not drawn by
    /// estimate, so no offset puts the detail there; where the detail reports
    /// itself does.
    struct OpenDetail: Sendable {
        let albumId: String
        var scrolledPast: CGFloat = 0
    }

    /// How the grid stands when the panel comes and goes.
    struct Scene: Sendable, CustomTestStringConvertible {
        /// Every page loaded up front, or each page loading as its rows show.
        let preloaded: Bool
        let open: OpenDetail?
        let scrolledTo: CGFloat

        var testDescription: String {
            "preloaded \(preloaded), open \(open?.albumId ?? "none"), at \(scrolledTo), detail \(open?.scrolledPast ?? 0) past the top"
        }
    }

    @Test(
        "a column change keeps the slot on top as the panel springs",
        arguments: [
            // Album 100's row has more than half of itself in view, and the
            // row above less, wherever the lazy grid places them: it places
            // a row it jumps to within the grid's 32 point spacing of where
            // the rows above would put it.
            Scene(preloaded: false, open: nil, scrolledTo: 5900),
            Scene(preloaded: true, open: nil, scrolledTo: 5900),
            // The detail under the row holding album 100, which has less than
            // half of itself in view, so the detail is the slot on top.
            Scene(
                preloaded: false,
                open: OpenDetail(albumId: "grid-100"),
                scrolledTo: 6050
            ),
            // The same detail partly scrolled past, so it is the slot on top.
            Scene(
                preloaded: true,
                open: OpenDetail(albumId: "grid-100", scrolledPast: 60),
                scrolledTo: 6000
            ),
        ]
    )
    func columnChangeKeepsTopSlot(scene: Scene) async throws {
        let stage = Stage()
        var hostedList: AlbumList?
        let hosted = try await HostedAlbumGrid.host(
            preloaded: scene.preloaded,
            openAlbumId: scene.open?.albumId
        ) { list in
            hostedList = list
            return Harness(stage: stage, list: list)
        }
        let list = try #require(hostedList)
        let detailOpen = scene.open != nil
        let slot: AlbumGridCell.Identity =
            scene.open.map { .detail($0.albumId) }
            ?? .album("grid-\(Stage.centeredPosition)")
        let move = { (show: Bool) in
            try await stage.movePanel(
                show: show,
                in: hosted,
                list: list,
                slot: slot
            )
        }
        defer { hosted.window.close() }
        let scrollView = try #require(hosted.scrollView)
        let offset = { scrollView.contentView.bounds.origin.y }
        // With a detail open the grid places the rows it has not drawn by
        // estimate, so the offset is no measure; where the detail sits is.
        let top = { try Self.slotTop(slot, in: hosted) }
        let place = { try detailOpen ? top() : offset() }

        scrollView.contentView.scroll(to: NSPoint(x: 0, y: scene.scrolledTo))
        scrollView.reflectScrolledClipView(scrollView.contentView)
        try await stage.comeToRest(
            columns: Stage.wideColumns,
            in: hosted,
            list: list,
            slot: slot
        )
        try await stage.scrollDetailPast(
            scene.open?.scrolledPast ?? 0,
            in: hosted,
            list: list,
            detail: slot
        )
        let before = try place()
        let beforeTop = try top()

        try await move(true)
        let narrowed = try place()
        let narrowedTop = try top()
        #expect(abs(narrowedTop - beforeTop) < 1)
        if !detailOpen {
            // Fewer columns put the slot on top further down the content.
            #expect(narrowed > before)
        }

        try await move(false)
        let back = try place()
        // Back at five columns the slot on top is the one that was, where
        // it was.
        let backTop = try top()
        #expect(abs(backTop - beforeTop) < 1)

        // Going back and forth again returns to the same places.
        try await move(true)
        #expect(try abs(place() - narrowed) < 1)
        try await move(false)
        #expect(try abs(place() - back) < 1)
    }

    /// The slot's position below the grid's visible top after its layout pass.
    private static func slotTop(
        _ id: AlbumGridCell.Identity,
        in hosted: HostedAlbumGrid,
    ) throws -> CGFloat {
        let scroll = try #require(hosted.scrollView)
        let document = try #require(
            scroll.documentView as? AlbumGridDocumentView
        )
        let frame = try #require(document.slots[id]?.view.frame)
        return frame.minY - scroll.contentView.bounds.minY
    }
}

extension AlbumGridResizeTests {
    @Test(
        "A card that a scroll brings into view during a column change starts where the old rows had it"
    )
    func aHeldCardDuringAMotionIsNoScroll() async throws {
        let albums = (0..<200)
            .map { number in
                FakeAlbumPage.album(number: number, tracks: 1, hasCover: false)
            }
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: FakeAppHandle(albumRows: albums.map(\.appearance))
        ) { run in
            let before = try #require(run.recording.passes().last)
            let over = try await run.overBudget(
                .libraryGrid(.scrollDuringColumnChange),
                performing: {
                    try await Self.expectHeldCardFromItsOldPlace(
                        run,
                        albums,
                        before: before
                    )
                }
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Narrows the window across a column count and scrolls a card into view
    /// while the cards move, and expects that card to come from its place in
    /// the rows of `before`.
    private static func expectHeldCardFromItsOldPlace(
        _ run: GridWindow,
        _ albums: [FakeAlbumPage],
        before: MotionRecording.Pass
    ) async throws {
        let columns = GridMotionChecks.topRow(before).count
        // With the clock standing, no card leaves its place in the old rows
        // until the test starts the clock, which then creeps.
        try await run.window.holdingMotion { clock in
            let (changed, narrowed) = try await narrowTwice(
                run,
                clock: clock,
                from: columns
            )
            // The first card of the seventh row, which only the scroll
            // brings near the view.
            let late = 6 * GridMotionChecks.topRow(narrowed).count
            let lateId = albums[late].album.id
            #expect(
                GridMotionChecks.card(ofAlbum: lateId, in: narrowed) == nil
            )
            let sample = try await sampleAfterScroll(
                run,
                by: try 5 * rowPitch(albums, in: narrowed)
            )

            let card = try #require(
                GridMotionChecks.cardInView(ofAlbum: lateId, in: sample),
                "the scroll brought no card of \(lateId)"
            )
            let spring = try #require(
                changed.spring,
                "the column change ran no spring"
            )
            // The clock creeps, so the motion has carried the card some way
            // from its old place to its new one.
            let scrolled = try #require(run.recording.passes().last)
            let expected = GridMotionChecks.between(
                try oldPlace(
                    of: late,
                    albums,
                    in: before,
                    offset: sample.offset
                ),
                try #require(
                    GridMotionChecks.cardInView(ofAlbum: lateId, in: scrolled)
                ),
                clock.share(of: spring.spring, at: sample.time)
            )
            #expect(
                GridMotionChecks.distance(card, expected) <= 3,
                "the card stands at \(card), not \(expected)"
            )
        }
    }

    /// Where the rows of `before`, a pass at the top of the grid, put the
    /// card at list position `position`, in the grid's visible area once it
    /// has scrolled to `offset`.
    private static func oldPlace(
        of position: Int,
        _ albums: [FakeAlbumPage],
        in before: MotionRecording.Pass,
        offset: CGFloat
    ) throws -> CGRect {
        let columns = GridMotionChecks.topRow(before).count
        let card = { (position: Int) throws -> CGRect in
            try #require(
                GridMotionChecks.cardInView(
                    ofAlbum: albums[position].album.id,
                    in: before
                )
            )
        }
        let first = try card(0)
        let row = CGFloat(position / columns)
        return CGRect(
            x: try card(position % columns).minX,
            y: try first.minY + row * rowPitch(albums, in: before) - offset,
            width: first.width,
            height: first.height
        )
    }

    @Test(
        "A card that a column change resizes draws its cover over its new size until the picture of that size arrives"
    )
    func columnChangeKeepsCoversUntilTheirNewSizeArrives() async throws {
        // Covers with more pixels than either size of a card's cover, so
        // that each size decodes its own picture.
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.shortAlbums,
                coverPixels: 512
            ),
            pictures: true
        ) { run in
            try await run.waitForCovers()
            let document = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: AlbumGridDocumentView.self)
            )
            let inView = {
                document.cards.filter {
                    document.visibleRect.contains($0.value.modelFrame)
                }
            }
            let narrowest = try #require(inView().first?.value).frame.width
            let shown = document.cards.mapValues(\.face)
            let line = run.app.line
            line.hold(call: "fetchLibraryImageBytes")

            let over = try await run.overBudget(
                .libraryGrid(.resizeGridColumns),
                performing: {
                    AlbumGridColumnChangeTests.resize(
                        run.window,
                        toWidth: 1_100
                    )
                    try await run.settled("the narrower grid to come to rest")
                    #expect(line.imagesOwed > 0)
                    for (id, card) in inView() {
                        #expect(card.frame.width != narrowest)
                        #expect(card.face == shown[id])
                    }
                    try await run.waitForCovers()
                    try Self.expectCovers(in: run)
                    line.release(call: "fetchLibraryImageBytes")
                }
            )

            #expect(!inView().isEmpty)
            let scale = run.window.backingScaleFactor
            for (id, card) in inView() {
                #expect(card.face != shown[id])
                guard case .image(let picture) = card.face else {
                    Issue.record("\(id) shows no picture")
                    continue
                }
                #expect(
                    picture.width
                        == Int((card.cover.bounds.width * scale).rounded())
                )
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Expects the newest picture to show each cover in view over the whole
    /// of its place: its colour stands near two opposite corners.
    private static func expectCovers(in run: GridWindow) throws {
        let pass = try #require(run.recording.passes().last)
        let pixels = try #require(run.recording.frames().last).pixels()
        let cards = GridMotionChecks.cards(pass)
            .filter { pass.visible.contains($0.value) }
        #expect(!cards.isEmpty)
        for (key, card) in cards {
            let cover = GridMotionChecks.coverRect(in: card)
                .insetBy(dx: 12, dy: 12)
            let colour = try #require(
                GridMotionChecks.coverColour(
                    of: key,
                    in: pass,
                    titles: run.recorder.titles
                )
            )
            for point in [
                CGPoint(x: cover.minX, y: cover.minY),
                CGPoint(x: cover.maxX, y: cover.maxY),
            ] {
                #expect(
                    MotionRecording.Pixels.similar(
                        pixels.colour(x: Int(point.x), y: Int(point.y)),
                        colour
                    ),
                    "\(key) draws no cover at \(point)"
                )
            }
        }
    }

    /// Narrows the window across a column count, starts `clock`, and narrows
    /// it again within the new count. Returns the grid's pass at the column
    /// change and its pass at the second width.
    private static func narrowTwice(
        _ run: GridWindow,
        clock: NSWindow.HeldClock,
        from columns: Int
    ) async throws -> (MotionRecording.Pass, MotionRecording.Pass) {
        AlbumGridColumnChangeTests.resize(run.window, toWidth: 1_100)
        try await Wait.until("the column change to start") {
            run.recording.passes().last?.motion == true
        }
        try await clock.startMotions()
        let changed = try #require(run.recording.passes().last)
        let narrowColumns = GridMotionChecks.topRow(changed).count
        try #require(narrowColumns < columns)

        let resized = CACurrentMediaTime()
        AlbumGridColumnChangeTests.resize(run.window, toWidth: 1_060)
        try await Wait.until("the grid to lay out the second width") {
            run.recording.passes().last.map { $0.time > resized } == true
        }
        let second = try #require(run.recording.passes().last)
        try #require(GridMotionChecks.topRow(second).count == narrowColumns)
        return (changed, second)
    }

    /// How far apart the tops of two rows of cards are in `pass`.
    private static func rowPitch(
        _ albums: [FakeAlbumPage],
        in pass: MotionRecording.Pass
    ) throws -> CGFloat {
        let columns = GridMotionChecks.topRow(pass).count
        let top = { (position: Int) throws -> CGFloat in
            try #require(
                GridMotionChecks.card(
                    ofAlbum: albums[position].album.id,
                    in: pass
                )
            )
            .frame.minY
        }
        return try top(columns) - top(0)
    }

    /// Scrolls the grid by `delta`, and returns a sample of the motion taken
    /// after the scroll.
    private static func sampleAfterScroll(
        _ run: GridWindow,
        by delta: CGFloat
    ) async throws -> MotionRecording.Sample {
        try await run.scroll(by: delta)
        let scrolled = CACurrentMediaTime()
        try await Wait.until("a sample of the scrolled grid") {
            run.recording.samples().last
                .map { $0.motion && $0.time > scrolled } == true
        }
        return try #require(run.recording.samples().last)
    }
}
