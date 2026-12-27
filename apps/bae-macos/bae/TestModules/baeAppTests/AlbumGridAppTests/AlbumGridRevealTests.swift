import AppKit
import BaeKit
import BaeKitServices
import Combine
import FakeCore
import Observation
import SwiftUI
import Synchronization
import Testing

@testable import AlbumGrid
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The grid revealing an album, and a track in the album's detail, as Go to
/// Now Playing and a track picked in search ask it to.
@MainActor
@Suite("MacAlbumGrid revealing a track", .serialized)
struct AlbumGridRevealTests {
    /// Measure the flash and frame together; separate callbacks can pair
    /// a new flash with a position from the previous layout.
    struct Placement: Equatable {
        let trackId: String
        let frame: CGRect
        /// How many flashes the row had received when it sat there.
        let flashes: Int
    }

    @Observable
    @MainActor
    final class Stage {
        /// Whether the open album's detail has laid out its track rows, as
        /// it does once the album's release has loaded.
        var rowsShown = true
        /// Where each track row sits below the top of the detail.
        private(set) var rowFrames: [String: CGRect] = [:]
        /// The track the grid tells the open album's detail it is revealing,
        /// as the detail last saw it.
        var revealing: String?
        /// How many flashes each track's row received.
        private(set) var flashes: [String: Int] = [:]
        /// The last track flashed, and where its row sat when the flash came.
        private(set) var flashed: Placement?

        /// How many flashes the rows received in all.
        var flashCount: Int {
            flashes.values.reduce(0, +)
        }

        func recordFlash(for trackId: String) {
            flashes[trackId, default: 0] += 1
        }

        func recordPlacement(_ placement: Placement) {
            rowFrames[placement.trackId] = placement.frame
            if placement.flashes > 0,
                flashed?.trackId != placement.trackId
                    || flashed?.flashes != placement.flashes
            {
                flashed = placement
            }
        }
    }

    /// Thirty 40-point track rows, `<album>-t0` to `<album>-t29`, in place
    /// of the album's detail.
    struct TrackRows: View {
        @Environment(UiStore.self)
        private var uiStore
        @Environment(\.revealedTrack)
        private var revealedTrack
        let albumId: String
        let stage: Stage

        nonisolated static let detailSpace = "detail"

        var body: some View {
            VStack(spacing: 0) {
                if stage.rowsShown {
                    ForEach(0..<30, id: \.self) { index in
                        row("\(albumId)-t\(index)")
                    }
                }
                else {
                    Color.clear.frame(height: 200)
                }
            }
            .coordinateSpace(name: Self.detailSpace)
            .onChange(of: revealedTrack?.id, initial: true) { _, trackId in
                stage.revealing = trackId
            }
        }

        private func row(_ trackId: String) -> some View {
            let flashes = stage.flashes[trackId] ?? 0
            return Text(verbatim: trackId)
                .frame(maxWidth: .infinity, minHeight: 40, maxHeight: 40)
                .revealsAsTrackRow(trackId)
                .onGeometryChange(for: Placement.self) { geometry in
                    Placement(
                        trackId: trackId,
                        frame: geometry.frame(in: .named(Self.detailSpace)),
                        flashes: flashes
                    )
                } action: { placement in
                    stage.recordPlacement(placement)
                }
                .onReceive(uiStore.trackFlashes) { flashed in
                    if flashed == trackId {
                        stage.recordFlash(for: trackId)
                    }
                }
        }
    }

    /// The grid with its scrolls made at once: the test host's window is
    /// off screen, where SwiftUI never advances an animated scroll.
    struct Harness: View {
        let stage: Stage
        let albums: BrowseListSlot<AlbumList, BridgeSortCriterion>
        let first: AlbumGridSource
        let state: AlbumGridState?

        var body: some View {
            MacAlbumGrid(
                albums: albums,
                showing: first,
                fullWidth: false,
                selection: AlbumGridSelection(),
                onPlay: { _ in },
                onAddToQueue: { _ in },
                onAddNext: { _ in },
                onDeleteAlbum: { _ in },
                state: state,
                expansionContent: { albumId, _ in
                    TrackRows(albumId: albumId, stage: stage)
                }
            )
            .transaction { $0.disablesAnimations = true }
            .environment(\.albumGridAnimates, false)
            .hostedAsMainContent()
        }
    }

    @Test("a track in another artist's grid is revealed beneath its album row")
    func groupedTrackScrolledIntoView() async throws {
        let stage = Stage()
        let requestedSections = Mutex<[String?]>([])
        let recordSection: @Sendable (String?) -> Void = { sectionId in
            requestedSections.withLock { $0.append(sectionId) }
        }
        let sections: [BridgeLibraryBrowseSection] = [
            .fixture(
                "artist-a",
                title: "Artist A",
                firstPosition: 0,
                albumCount: 203
            ),
            .fixture(
                "artist-b",
                title: "Artist B",
                firstPosition: 203,
                albumCount: 202
            ),
            .fixture(
                "artist-c",
                title: "Artist C",
                firstPosition: 405,
                albumCount: 195
            ),
        ]
        let hosted = try await HostedAlbumGrid.host(
            preloaded: false,
            sections: sections,
            onPlaceRead: recordSection
        ) { list in
            let shown = AlbumGridSource(list: list, sortCriteria: [])
            return Harness(
                stage: stage,
                albums: BrowseListSlot(showing: shown),
                first: shown,
                state: nil
            )
        }
        defer { hosted.window.close() }
        hosted.uiStore.navigateToAlbum("grid-404", trackId: "grid-404-t28")
        try await revealed("grid-404-t28", in: hosted, stage)
        #expect(stage.flashCount == 1)
        #expect(try inView(stage.rowFrames["grid-404-t28"], of: hosted))
        // The reveal asks for the album's first card, in no group. Once the
        // grid keeps the album's card on top, it follows that card, in the
        // group the card is in.
        #expect(requestedSections.withLock { $0 }.first == .some(nil))
    }

    @Test("a track far down the grid is scrolled into view, then flashed")
    func farTrackScrolledIntoView() async throws {
        let stage = Stage()
        try await withGrid(stage) { hosted, albums in
            let track = "\(albums.far)-t28"
            hosted.uiStore.navigateToAlbum(albums.far, trackId: track)
            try await revealed(track, in: hosted, stage)

            #expect(try inView(stage.rowFrames[track], of: hosted))
            #expect(stage.flashCount == 1)
            #expect(try inView(stage.flashed?.frame, of: hosted))
        }
    }

    @Test("a track already in view is flashed where it is")
    func trackInViewFlashedInPlace() async throws {
        let stage = Stage()
        try await withGrid(stage, open: 0) { hosted, albums in
            let track = "\(albums.first)-t1"
            let scrollView = try #require(hosted.scrollView)
            try await Wait.until("the open album's rows to be laid out") {
                stage.rowFrames[track] != nil
            }
            #expect(try inView(stage.rowFrames[track], of: hosted))

            hosted.uiStore.navigateToAlbum(albums.first, trackId: track)
            try await revealed(track, in: hosted, stage)

            #expect(scrollView.contentView.bounds.origin.y == 0)
            #expect(stage.flashCount == 1)
        }
    }

    @Test("a track below the fold of an open album is scrolled into view")
    func openAlbumTrackScrolledIntoView() async throws {
        let stage = Stage()
        try await withGrid(stage, open: 0) { hosted, albums in
            let track = "\(albums.first)-t28"
            try await Wait.until("the open album's rows to be laid out") {
                stage.rowFrames[track] != nil
            }
            #expect(try !inView(stage.rowFrames[track], of: hosted))

            hosted.uiStore.navigateToAlbum(albums.first, trackId: track)
            try await revealed(track, in: hosted, stage)

            #expect(try inView(stage.rowFrames[track], of: hosted))
            #expect(try inView(stage.flashed?.frame, of: hosted))
        }
    }

    @Test("the reveal waits for the track's row to be laid out")
    func revealWaitsForRow() async throws {
        let stage = Stage()
        stage.rowsShown = false
        try await withGrid(stage) { hosted, albums in
            let track = "\(albums.far)-t28"
            hosted.uiStore.navigateToAlbum(albums.far, trackId: track)
            try await hosted.untilScrolled()
            try await hosted.settle()
            #expect(stage.flashed == nil)

            stage.rowsShown = true
            try await revealed(track, in: hosted, stage)
            #expect(try inView(stage.rowFrames[track], of: hosted))
            #expect(try inView(stage.flashed?.frame, of: hosted))
        }
    }

    @Test("closing the album gives up a reveal still waiting for its row")
    func closingAlbumEndsReveal() async throws {
        let stage = Stage()
        stage.rowsShown = false
        try await withGrid(stage) { hosted, albums in
            hosted.uiStore.navigateToAlbum(
                albums.far,
                trackId: "\(albums.far)-t28"
            )
            try await hosted.untilScrolled()
            try await hosted.settle()
            #expect(stage.revealing == "\(albums.far)-t28")
            hosted.uiStore.closeAlbumDetail()
            try await hosted.settle()

            // Opening the album again later reveals and flashes nothing.
            hosted.uiStore.selectAlbum(albums.far)
            stage.rowsShown = true
            try await hosted.settle()
            try await Wait.until {
                stage.rowFrames["\(albums.far)-t29"] != nil
            }
            try await hosted.settle()
            #expect(stage.revealing == nil)
            #expect(stage.flashed == nil)
        }
    }

    @Test("an album revealed alone is scrolled to with nothing flashed")
    func albumAloneFlashesNothing() async throws {
        let stage = Stage()
        try await withGrid(stage) { hosted, albums in
            hosted.uiStore.navigateToAlbum(albums.far)
            try await hosted.settle()
            try await Wait.until {
                stage.rowFrames["\(albums.far)-t0"] != nil
            }
            try await hosted.settle()

            #expect(stage.flashed == nil)
        }
    }
}

extension AlbumGridRevealTests {
    @Test("asking again for a track already shown reveals it again")
    func repeatRevealFlashesAgain() async throws {
        let stage = Stage()
        try await withGrid(stage) { hosted, albums in
            let track = "\(albums.far)-t28"
            hosted.uiStore.navigateToAlbum(albums.far, trackId: track)
            try await revealed(track, in: hosted, stage)
            hosted.uiStore.navigateToAlbum(albums.far, trackId: track)
            try await hosted.settle()
            try await Wait.until { stage.flashed?.flashes == 2 }

            #expect(stage.revealing == nil)
            #expect(stage.flashCount == 2)
            #expect(try inView(stage.flashed?.frame, of: hosted))
        }
    }

    @Test("a reveal of an album the grid has no card of ends where it is")
    func albumWithNoCardEndsReveal() async throws {
        let stage = Stage()
        let albumId = "no-such-album"
        try await withGrid(stage, missingAlbums: [albumId]) { hosted, _ in
            let top = try #require(hosted.scrollView).contentView.bounds
                .origin

            hosted.uiStore.navigateToAlbum(albumId)
            try await hosted.settle()

            #expect(
                try #require(hosted.scrollView).contentView.bounds.origin
                    == top
            )
            #expect(stage.flashed == nil)
        }
    }
}

extension AlbumGridRevealTests {
    /// Shows the grid over the fake with the album at `open` preselected.
    private func withGrid<Value>(
        _ stage: Stage,
        open: Int? = nil,
        missingAlbums: Set<String> = [],
        _ body: (HostedAlbumGrid, Albums) async throws -> Value
    ) async throws -> Value {
        try await GridHost.alone {
            let pages = GridLibraryFixture.albums
            let ids = Albums(ids: pages.map { $0.album.id })
            let handle = FakeAppHandle(
                albumRows: pages.map(\.appearance),
                albumPages: pages,
                missingAlbums: missingAlbums
            )
            return try await FakeApp.with(handle: handle) { app in
                let hosted = try await HostedAlbumGrid.hostInApp(
                    app,
                    openAlbumId: open.map { ids.ids[$0] }
                ) { albums, shown, state in
                    Harness(
                        stage: stage,
                        albums: albums,
                        first: shown,
                        state: state
                    )
                }
                defer {
                    hosted.window.close()
                    hosted.window.contentView = nil
                }
                return try await body(hosted, ids)
            }
        }
    }

    /// The library's album ids in grid order: the fixture's 40 albums. The
    /// far one is two thirds down, below the first window of rows.
    struct Albums {
        let ids: [String]
        var first: String { ids[0] }
        var far: String { ids[ids.count * 2 / 3] }
    }

    /// Whether `frame`, below the top of the detail, is wholly inside the
    /// visible area.
    private func inView(_ frame: CGRect?, of hosted: HostedAlbumGrid) throws
        -> Bool
    {
        hosted.detailFrameInView(try #require(frame))
    }

    /// Return once the reveal of `trackId` has ended with the track flashed,
    /// and the grid has come to rest.
    private func revealed(
        _ trackId: String,
        in hosted: HostedAlbumGrid,
        _ stage: Stage
    ) async throws {
        try await hosted.settle()
        try await Wait.until(
            """
            the reveal of \(trackId) to end flashed; revealing \
            \(String(describing: stage.revealing)), flashed \
            \(String(describing: stage.flashed)), scrolled to \
            \(String(describing: hosted.scrollView?.contentView.bounds)), \
            \(stage.rowFrames.count) rows laid out, document \
            \(String(describing: hosted.scrollView?.documentView?.frame)), \
            detail top \(String(describing: hosted.detailTop)), row \
            \(String(describing: stage.rowFrames[trackId]))
            """,
            within: 15
        ) {
            stage.revealing == nil && stage.flashed?.trackId == trackId
        }
        try await hosted.settle()
    }
}

extension AlbumGridRevealTests {
    @Test(
        "A reveal of an album that moved keeps the rows still until the moved rows are drawn"
    )
    func aRevealKeepsTheRowsStillUntilTheMovedRowsAreDrawn() async throws {
        let albums = (0..<200)
            .map { number in
                FakeAlbumPage.album(number: number, tracks: 1, hasCover: false)
            }
        let moved = albums[1]
        let handle = FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            pagesAlbumGrid: true,
            albumChange: .list
        )
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: handle
        ) { run in
            let line = try #require(run.fake).line
            let start = try #require(run.recording.passes().last)
            let card = { (number: Int, pass: MotionRecording.Pass) in
                GridMotionChecks.cardInView(
                    ofAlbum: albums[number].album.id,
                    in: pass
                )
            }
            let firstRow = try #require(card(0, start)).minY
            try await run.clickAndSettle(card: moved.album.title, then: .open)

            // A write moves the album far down. Core places it, and the
            // list's rows have yet to answer.
            line.hold(read: "AlbumsListViewSubscription")
            var rows = albums.map(\.appearance)
            rows.insert(rows.remove(at: 1), at: 150)
            try #require(run.handle.albumArea).changeList(rows: rows)
            try await run.settled("core to place the moved album")

            let mark = run.recording.passes().count
            let offset = start.offset
            let over = try await run.overBudget(
                .libraryGrid(.revealMovedAlbum),
                settling: "the grid to scroll to the moved album",
                until: {
                    run.recording.passes().last.map { $0.offset != offset }
                        == true
                }
            ) {
                run.target.uiStore.navigateToAlbum(moved.album.id)
                try await run.settled("the reveal to wait for the rows")
                #expect(run.recording.passes().last?.offset == offset)
                while line.handOn(read: "AlbumsListViewSubscription") {
                    try await run.settled("the grid to take the rows")
                }
            }

            let passes = run.recording.passes().dropFirst(mark)
            #expect(
                passes.filter { $0.offset != offset }
                    .allSatisfy { card(1, $0) != nil },
                "the grid scrolled before it drew the moved card"
            )
            let after = try #require(run.recording.passes().last)
            #expect(abs(try #require(card(1, after)).minY - firstRow) < 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A scroll ends a reveal whose track's page still reads")
    func aScrollEndsTheReveal() async throws {
        // Below the first screen of the grid.
        let page = GridLibraryFixture.albums[26]
        let track = try #require(
            page.page.trackList.trackGroups.first?.tracks.first
        )
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let line = try #require(run.fake).line
            var flashed: [String] = []
            let flashes = run.target.uiStore.trackFlashes.sink {
                flashed.append($0)
            }
            defer { flashes.cancel() }
            line.hold(read: "AlbumTrackListSubscription")

            let over = try await run.overBudget(
                .libraryGrid(.scrollEndsReveal),
                performing: {
                    run.target.uiStore.navigateToAlbum(
                        page.album.id,
                        trackId: track.id
                    )
                    try await run.settled("the grid to scroll to the album")
                    let revealed = try #require(run.recording.passes().last)
                    try #require(revealed.offset > 0)
                    try await run.scroll(by: 10)
                    while line.handOn(read: "AlbumTrackListSubscription") {
                        try await run.settled("the album's detail to open")
                    }
                }
            )

            #expect(run.showsDetail(of: page.album.id))
            #expect(try run.lists(track.title))
            #expect(flashed.isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A revealed track flashes once the opening detail has come to rest")
    func theFlashWaitsForTheOpeningToRest() async throws {
        let page = GridLibraryFixture.albums[0]
        let track = try #require(
            page.page.trackList.trackGroups.first?.tracks.first
        )
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            /// Each flash, and whether the grid's last pass ran a motion.
            var flashed: [(trackId: String, moving: Bool)] = []
            let flashes = run.target.uiStore.trackFlashes.sink { trackId in
                flashed.append(
                    (trackId, run.recording.passes().last?.motion == true)
                )
            }
            defer { flashes.cancel() }
            let mark = run.recording.passes().count

            let over = try await run.overBudget(
                .libraryGrid(.revealTrack),
                settling: "the reveal to flash the track",
                until: { !flashed.isEmpty }
            ) {
                run.target.uiStore.navigateToAlbum(
                    page.album.id,
                    trackId: track.id
                )
            }

            let opening = run.recording.passes().dropFirst(mark)
                .contains { $0.motion }
            #expect(opening, "the detail opened with no motion")
            #expect(flashed.map(\.trackId) == [track.id])
            #expect(flashed.allSatisfy { !$0.moving })
            #expect(try run.lists(track.title))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
