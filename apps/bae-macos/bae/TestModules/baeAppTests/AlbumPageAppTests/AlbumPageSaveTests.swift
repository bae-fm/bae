import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Testing

@testable import MacComponents
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The rows of an album page's track list while Save as writes one of the
/// tracks.
///
/// Spec, §4.6: each row of the track shows a ring in place of its length,
/// which a screen reader reads as Saving.
@MainActor
@Suite("A save of a track on an album's page", .serialized)
struct AlbumPageSaveTests {
    @Test("A save of one track runs the ring's body for its row alone")
    func aSaveRunsTheRingOfItsOwnRowAlone() async throws {
        try await PageAlbum.open { run in
            let row = try run.trackRow(PageAlbum.tracks[1]).view
            let saves = try #require(
                run.handle.fakeTransfers.trackSaveShares.value
            )
            let key = Data(PageAlbum.trackId(1).utf8)
            @MainActor
            func ring() -> ProgressRingNSView? {
                row.firstDescendant(ofType: ProgressRingNSView.self)
            }

            var over = try await run.overBudget(.albumDetail(.startTrackSave)) {
                saves.deliver([ShareChange(key: key, value: 0.25)])
                try await run.settled("the row to show the ring") {
                    ring() != nil
                }
            }
            #expect(run.viewWork.bodyRuns == ["TrackSaveRing": 1])

            over += try await run.overBudget(.albumDetail(.endTrackSave)) {
                saves.deliver([ShareChange(key: key, value: nil)])
                try await run.settled("the row to show its length") {
                    ring() == nil
                }
            }
            #expect(run.viewWork.bodyRuns == ["TrackSaveRing": 1])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A row being saved takes its clicks, and a search row says Saving")
    func aRowBeingSavedTakesItsClicks() async throws {
        let clock = ManualClock()
        let track = WindowAlbum.listedTracks[2]
        let title = track.display.title
        let other = WindowAlbum.listedTracks[0].display.title
        try await WindowAlbum.open(
            playAnswer: .fake(
                .playing(track: .fake(track)),
                volume: 0.25
            ),
            prepare: Self.oweEmptyQueue,
            searchResults: [title: .fake(tracks: [track])],
            searchClock: clock
        ) { run, app in
            try await run.openPage(of: PageAlbum.title)
            let row = try SavedRow(of: track, in: run, app: app)

            // The point that the middle of the row's ring covers, which the
            // row's length covers while no save runs.
            try await row.save(0.25)
            let point = try row.pointUnderTheRing()
            try await row.save(nil)

            try await run.withKeyFocus {
                let onLength = try await run.answers(at: point, picked: other)
                #expect(onLength.pickedAfterClick == [])
                #expect(onLength.playsOfDoubleClick == 1)
                #expect(onLength.menu.contains("Credits"), "\(onLength.menu)")

                try await row.save(0.25)
                let onRing = try await run.answers(at: point, picked: other)
                #expect(onRing == onLength)

                // A search's row is one button, named by its words. The title
                // bar places the results card after its person menu appears.
                app.handle.fakeSync.syncStatus.values.owe(.fakeSynced())
                try await run.showResults(of: title, clock: clock)
                let saving = try row.searchNames()
                try await row.save(nil)
                let resting = try row.searchNames()
                #expect(resting.count == 1, "\(resting)")
                #expect(
                    resting.allSatisfy { $0.contains(track.durationLabel) },
                    "\(resting)"
                )
                #expect(
                    saving
                        == resting.map {
                            $0.replacingOccurrences(
                                of: track.durationLabel,
                                with: "Saving"
                            )
                        }
                )
                // The row built during the first save follows the next one.
                try await row.save(0.5)
                #expect(try row.searchNames() == saving)
            }
        }
    }

    /// A queue with nothing after the track that plays.
    private static func oweEmptyQueue(_ playback: FakePlayback) {
        playback.queueStatus.owe(.fake())
        playback.upNext.owe([])
    }
}

/// The album page's row of one track, whose saves the test starts and ends.
@MainActor
private struct SavedRow {
    let track: BridgeListedTrack
    let run: GridWindow
    let view: NSView
    let saves: FakeShareStream

    init(of track: BridgeListedTrack, in run: GridWindow, app: FakeApp) throws {
        self.track = track
        self.run = run
        view = try run.trackRow(track.display.title).view
        saves = try #require(
            app.handle.fakeTransfers.trackSaveShares.value
        )
    }

    /// The ring the row shows; nil while the track is not saved.
    var ring: ProgressRingNSView? {
        view.firstDescendant(ofType: ProgressRingNSView.self)
    }

    /// The point of the window that the middle of the ring covers, where a
    /// click reaches what is under the ring.
    func pointUnderTheRing() throws -> CGPoint {
        let drawn = try #require(ring)
        let middle = drawn.convert(
            NSPoint(x: drawn.bounds.midX, y: drawn.bounds.midY),
            to: nil
        )
        #expect(
            !HostedInput.views(under: middle, in: run.window).contains(drawn),
            "a click on the ring lands on it"
        )
        return CGPoint(x: middle.x, y: run.window.frame.height - middle.y)
    }

    /// Has the track's save write `share` of its file, or end with nil.
    func save(_ share: Double?) async throws {
        let key = Data(track.trackId.utf8)
        saves.deliver([ShareChange(key: key, value: share)])
        try await run.settled("the row to follow its save") {
            (ring != nil) == (share != nil)
        }
    }

    /// The names of the buttons that name the track, but for the now playing
    /// bar's: the search's row of it, while the search shows.
    func searchNames() throws -> [String] {
        try run.elements(of: .button)
            .flatMap { run.names($0) }
            .filter {
                $0.contains(track.display.title)
                    && !$0.hasPrefix("Now playing")
            }
    }
}

/// What a row answers to the clicks at one point of it.
private struct RowAnswers: Equatable {
    /// The picked tracks after a click, another row's track picked before it.
    let pickedAfterClick: [String]
    /// How many times a double click played.
    let playsOfDoubleClick: Int
    /// The lines of the menu a right click opened.
    let menu: [String]
}

extension GridWindow {
    /// Types `query` into the search field and waits for its results, after
    /// the pause in typing that `clock` counts.
    fileprivate func showResults(of query: String, clock: ManualClock)
        async throws
    {
        try await focusSearchField()
        try type(query)
        try await clock.untilSleeps(begun: 1)
        try await settled("the search to open")
        clock.advance(by: .milliseconds(300))
        try await settled("the search to show its results") {
            target.uiStore.showSearchPopover && searchResults?.query == query
        }
    }

    /// What the album page's row answers to a click, a double click and a
    /// right click at `point`. `picked` is the title of another row, which the
    /// test picks before the click.
    fileprivate func answers(at point: CGPoint, picked: String) async throws
        -> RowAnswers
    {
        let tracks = WindowAlbum.listedTracks.map(\.display.title)
        try queuedClick(at: textFrame(picked).center, modifiers: .command)
        try await settled("the other row to be picked") {
            try pickedTracks(of: tracks) == [picked]
        }
        try queuedClick(at: point, modifiers: [])
        try await settled()
        let pickedAfterClick = try pickedTracks(of: tracks)

        let plays = calls("playRelease").count
        try doubleClick(at: point)
        try await settled()
        let playsOfDoubleClick = calls("playRelease").count - plays

        try rightClick(at: point)
        try await settled("the row's menu to open") { OpenMenu.lines() != nil }
        let menu = OpenMenu.titles()
        try key(.escape)
        try await settled("the row's menu to close") { OpenMenu.lines() == nil }
        return RowAnswers(
            pickedAfterClick: pickedAfterClick,
            playsOfDoubleClick: playsOfDoubleClick,
            menu: menu
        )
    }
}
