import AppKit
import BaeKit
import Combine
import Observation
import SwiftUI
import Synchronization
import Testing

@testable import bae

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
        var rowFrames: [String: CGRect] = [:]
        /// The track the grid tells the open album's detail it is revealing,
        /// as the detail last saw it.
        var revealing: String?
        /// How many flashes each track's row received.
        var flashes: [String: Int] = [:]
        /// The last track flashed, and where its row sat when the flash came.
        var flashed: Placement?

        /// How many flashes the rows received in all.
        var flashCount: Int {
            flashes.values.reduce(0, +)
        }
    }

    /// Thirty 40-point track rows, `<album>-t0` to `<album>-t29`, in place
    /// of the album's detail.
    struct TrackRows: View {
        @Environment(UiStore.self)
        private var uiStore
        @Environment(\.revealedTrackId)
        private var revealedTrackId
        let albumId: String
        let stage: Stage

        static let detailSpace = "detail"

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
            .onChange(of: revealedTrackId, initial: true) { _, trackId in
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
                    stage.rowFrames[trackId] = placement.frame
                    if placement.flashes > 0,
                        stage.flashed?.trackId != trackId
                            || stage.flashed?.flashes != placement.flashes
                    {
                        stage.flashed = placement
                    }
                }
                .onReceive(uiStore.trackFlashes) { flashed in
                    if flashed == trackId {
                        stage.flashes[trackId] = flashes + 1
                    }
                }
        }
    }

    /// The grid with its scrolls made at once: the test host's window is
    /// off screen, where SwiftUI never advances an animated scroll.
    struct Harness: View {
        let stage: Stage
        let source: AlbumGridSource
        let state: AlbumGridState?

        var body: some View {
            MacAlbumGrid(
                source: source,
                fullWidth: false,
                selection: AlbumGridSelection(),
                onPlay: { _ in },
                onAddToQueue: { _ in },
                onAddNext: { _ in },
                onDeleteAlbum: { _ in },
                state: state,
                expansionContent: { albumId in
                    TrackRows(albumId: albumId, stage: stage)
                        .albumExpansionReading(false)
                        .albumExpansionShowing(albumId)
                }
            )
            .transaction { $0.disablesAnimations = true }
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
            Harness(
                stage: stage,
                source: AlbumGridSource(list: list, sortCriteria: []),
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

    /// Over the app's own list, this test and the two others that reveal a
    /// track of a closed album below the first rows (`revealWaitsForRow`,
    /// `repeatRevealFlashesAgain`) never see the row flashed: the grid stops
    /// at the album's card with the track's row laid out and not placed.
    /// They keep the fake grid until that is settled.
    @Test("a track far down the grid is scrolled into view, then flashed")
    func farTrackScrolledIntoView() async throws {
        let stage = Stage()
        let hosted = try await fakeGrid(stage, preloaded: false)
        defer { hosted.window.close() }

        hosted.uiStore.navigateToAlbum("grid-300", trackId: "grid-300-t28")
        try await revealed("grid-300-t28", in: hosted, stage)

        #expect(try inView(stage.rowFrames["grid-300-t28"], of: hosted))
        #expect(stage.flashCount == 1)
        #expect(try inView(stage.flashed?.frame, of: hosted))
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
        let hosted = try await fakeGrid(stage, preloaded: false)
        defer { hosted.window.close() }

        hosted.uiStore.navigateToAlbum("grid-300", trackId: "grid-300-t28")
        try await hosted.untilScrolled()
        try await hosted.settle()
        #expect(stage.flashed == nil)

        stage.rowsShown = true
        try await revealed("grid-300-t28", in: hosted, stage)
        #expect(try inView(stage.rowFrames["grid-300-t28"], of: hosted))
        #expect(try inView(stage.flashed?.frame, of: hosted))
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
            try await hosted.settleAnswered(albums.list)
            #expect(stage.revealing == "\(albums.far)-t28")
            hosted.uiStore.closeAlbumDetail()
            try await hosted.settleAnswered(albums.list)

            // Opening the album again later reveals and flashes nothing.
            hosted.uiStore.selectAlbum(albums.far)
            stage.rowsShown = true
            try await Wait.until {
                stage.rowFrames["\(albums.far)-t29"] != nil
            }
            try await hosted.settleAnswered(albums.list)
            #expect(stage.revealing == nil)
            #expect(stage.flashed == nil)
        }
    }

    @Test("an album revealed alone is scrolled to with nothing flashed")
    func albumAloneFlashesNothing() async throws {
        let stage = Stage()
        try await withGrid(stage) { hosted, albums in
            hosted.uiStore.navigateToAlbum(albums.far)
            try await Wait.until {
                stage.rowFrames["\(albums.far)-t0"] != nil
            }
            try await hosted.settleAnswered(albums.list)

            #expect(stage.flashed == nil)
        }
    }
}

extension AlbumGridRevealTests {
    @Test("asking again for a track already shown reveals it again")
    func repeatRevealFlashesAgain() async throws {
        let stage = Stage()
        let hosted = try await fakeGrid(stage, preloaded: false)
        defer { hosted.window.close() }

        hosted.uiStore.navigateToAlbum("grid-300", trackId: "grid-300-t28")
        try await revealed("grid-300-t28", in: hosted, stage)
        hosted.uiStore.navigateToAlbum("grid-300", trackId: "grid-300-t28")
        try await Wait.until { stage.flashed?.flashes == 2 }
        try await hosted.settle()

        #expect(stage.revealing == nil)
        #expect(stage.flashCount == 2)
        #expect(try inView(stage.flashed?.frame, of: hosted))
    }

    @Test("a reveal of an album the grid has no card of ends where it is")
    func albumWithNoCardEndsReveal() async throws {
        let stage = Stage()
        try await withGrid(stage) { hosted, albums in
            let top = try #require(hosted.scrollView).contentView.bounds
                .origin

            hosted.uiStore.navigateToAlbum("no-such-album")
            try await hosted.settleAnswered(albums.list)

            #expect(
                try #require(hosted.scrollView).contentView.bounds.origin
                    == top
            )
            #expect(stage.flashed == nil)
        }
    }
}

extension AlbumGridRevealTests {
    /// The library's grid over the app's own list and stores, with the
    /// albums' ids in grid order, for the length of `body`. `open` is the
    /// position of the album whose detail is open from the start. The
    /// session's grid state and the selected album are put back after.
    private func withGrid<Value>(
        _ stage: Stage,
        open: Int? = nil,
        _ body: (HostedAlbumGrid, Albums) async throws -> Value
    ) async throws -> Value {
        let target = try await GridHost.library()
        return try await GridHost.alone {
            target.libraryBrowseSession.startGridFromNothing()
            let ids = Albums(
                ids: try await HostedAlbumGrid.albumIds(of: target),
                list: try await HostedAlbumGrid.appList(of: target)
            )
            target.uiStore.selectAlbum(open.map { ids.ids[$0] })
            let hosted = try await HostedAlbumGrid.hostInApp(target: target) {
                source,
                state in
                Harness(stage: stage, source: source, state: state)
            }
            do {
                let result = try await body(hosted, ids)
                await hosted.closeInApp(target: target)
                return result
            }
            catch {
                await hosted.closeInApp(target: target)
                throw error
            }
        }
    }

    /// The library's album ids in grid order: the fixture's 40 albums. The
    /// far one is two thirds down, below the first window of rows.
    struct Albums {
        let ids: [String]
        /// The app's own list the grid draws.
        let list: AlbumList
        var first: String { ids[0] }
        var far: String { ids[ids.count * 2 / 3] }
    }

    /// The grid over a fake list of 600 albums, `grid-0` to `grid-599`.
    func fakeGrid(_ stage: Stage, preloaded: Bool) async throws
        -> HostedAlbumGrid
    {
        try await HostedAlbumGrid.host(preloaded: preloaded) { list in
            Harness(
                stage: stage,
                source: AlbumGridSource(list: list, sortCriteria: []),
                state: nil
            )
        }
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
