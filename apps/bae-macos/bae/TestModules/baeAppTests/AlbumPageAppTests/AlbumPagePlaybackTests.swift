import AppKit
import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The album and track menus send playback commands with the tracks they
/// identify. The fake answers with the resulting playback and queue reads.
@MainActor
@Suite("Playing from an album's page", .serialized)
struct AlbumPagePlaybackTests {
    @Test("Play plays the album from its first track")
    func playPlaysTheAlbum() async throws {
        try await plays(.albumDetail(.playAlbum), via: .button, playing: 0)
    }

    @Test("Shuffle in the album's menu plays the album with shuffle on")
    func shufflePlaysTheAlbumShuffled() async throws {
        try await plays(
            .albumDetail(.shuffleAlbum),
            via: .albumMenu("Shuffle"),
            playing: 2,
            shuffled: true
        )
    }

    @Test("A double click on a track's row plays the album from that track")
    func doubleClickPlaysFromTheTrack() async throws {
        try await plays(
            .albumDetail(.playFromTrack),
            via: .doubleClick(2),
            playing: 2,
            start: 2
        )
    }

    @Test("A pause of the track that plays marks its row as paused")
    func pauseMarksTheRowPaused() async throws {
        let track = WindowAlbum.listedTracks[2]
        let now = BridgeNowPlayingTrack.fake(track)
        let title = track.display.title
        func seed(_ playback: FakePlayback) {
            playback.queueStatus.owe(
                .fake(hasContext: true, sourceTitle: PageAlbum.title)
            )
            playback.upNext.owe([])
        }
        try await WindowAlbum.open(prepare: seed) { run, app in
            let playback = app.handle.fakePlayback
            try await run.openPage(of: PageAlbum.title)
            playback.owePlaybackValues(
                .fake(.playing(track: now), volume: 0.25)
            )
            playback.timeline.owe(
                FakePlaybackState.timeline(of: now, positionMs: 0)
            )
            try await run.settled("the row of \(title) to mark it playing") {
                try run.pageMarksPlaying(title)
            }
            let mark = app.handle.line.calls.all.count
            try run.pressBarPause()
            try await run.settled("core to receive the pause") {
                app.handle.line.calls.all.dropFirst(mark)
                    .contains { $0.name == "pause" }
            }
            playback.owePlaybackValues(.fakePaused(now, volume: 0.25))
            try await run.settled("the row of \(title) to mark it paused") {
                try run.pageMarksPaused(title)
            }
            #expect(try !run.pageMarksPlaying(title))
        }
    }

    @Test("Play in a track's menu plays the album from that track")
    func playInTheMenuPlaysFromTheTrack() async throws {
        try await plays(
            .albumDetail(.playTrackFromMenu),
            via: .trackMenu(1, "Play"),
            playing: 1,
            start: 1
        )
    }

    @Test("Play in the menu of picked tracks plays them in the album's order")
    func playPickedPlaysThem() async throws {
        try await plays(
            .albumDetail(.playPickedTracks),
            via: .pickedMenu("Play 2 tracks"),
            playing: 1
        )
    }

    @Test("Play next in the album's menu puts its tracks first in Up next")
    func playNextPutsTheAlbumFirst() async throws {
        try await queues(
            .albumDetail(.playAlbumNext),
            via: .albumMenu("Play next"),
            adding: [0, 1, 2, 3],
            next: true
        )
    }

    @Test("Add to queue in the album's menu puts its tracks last in Up next")
    func addToQueuePutsTheAlbumLast() async throws {
        try await queues(
            .albumDetail(.addAlbumToQueue),
            via: .albumMenu("Add to queue"),
            adding: [0, 1, 2, 3],
            next: false
        )
    }

    @Test("Play next in a track's menu puts the track first in Up next")
    func playNextInTheMenuPutsTheTrackFirst() async throws {
        try await queues(
            .albumDetail(.playTrackNext),
            via: .trackMenu(1, "Play next"),
            adding: [1],
            next: true
        )
    }

    @Test("Add to queue in a track's menu puts the track last in Up next")
    func addToQueueInTheMenuPutsTheTrackLast() async throws {
        try await queues(
            .albumDetail(.addTrackToQueue),
            via: .trackMenu(1, "Add to queue"),
            adding: [1],
            next: false
        )
    }

    @Test("Play next in the menu of picked tracks puts them first in Up next")
    func playPickedNextPutsThemFirst() async throws {
        try await queues(
            .albumDetail(.playPickedNext),
            via: .pickedMenu("Play next"),
            adding: [1, 2],
            next: true
        )
    }

    @Test("Add to queue in the menu of picked tracks puts them last in Up next")
    func addPickedToQueuePutsThemLast() async throws {
        try await queues(
            .albumDetail(.addPickedToQueue),
            via: .pickedMenu("Add to queue"),
            adding: [1, 2],
            next: false
        )
    }

    private func plays(
        _ interaction: Interaction,
        via action: Action,
        playing index: Int,
        start: Int? = nil,
        shuffled: Bool = false
    ) async throws {
        let track = WindowAlbum.listedTracks[index]
        let first = start.map { PageAlbum.trackId($0) }
        let call =
            action.usesPicks
            ? RecordedCall(
                "playPickedTracks",
                "\(BridgeTrackList.release), \([PageAlbum.trackId(1), PageAlbum.trackId(2)])"
            )
            : RecordedCall(
                "playRelease",
                "\(PageAlbum.releaseId), \(String(describing: first)), \(shuffled)"
            )
        func seed(_ playback: FakePlayback) {
            playback.queueStatus.owe(.fake())
            playback.upNext.owe([])
        }
        try await WindowAlbum.open(
            playAnswer: Self.loading(track),
            prepare: seed
        ) { run, app in
            if action.usesPicks { try await run.openQueue() }
            try await run.openPage(of: PageAlbum.title)
            let perform = try await action.prepare(in: run)
            try await run.scoped(keyFocus: action.needsKeyFocus) {
                try await run.checkAlbumInteraction(
                    interaction,
                    call: call,
                    answer: {
                        try await owePlay(
                            track,
                            shuffled: shuffled,
                            usesPicks: action.usesPicks,
                            to: app.handle.fakePlayback,
                            in: run
                        )
                    },
                    perform
                )
            }
            #expect(try run.isPlaying(track.display.title))
            #expect(try run.pageMarksPlaying(track.display.title))
            if shuffled {
                #expect(
                    try run.element(named: "Turn off shuffle", as: .button)
                        != nil
                )
            }
            if action.usesPicks {
                #expect(try run.lists("These tracks"))
            }
        }
    }

    private func queues(
        _ interaction: Interaction,
        via action: Action,
        adding indices: [Int],
        next: Bool
    ) async throws {
        let initial = BridgeQueueEntry(
            entryId: "queued",
            track: WindowAlbum.listedTracks[3]
        )
        let added = indices.map {
            BridgeQueueEntry(
                entryId: "added-\($0)",
                track: WindowAlbum.listedTracks[$0]
            )
        }
        let rows = next ? added + [initial] : [initial] + added
        let ids = added.map(\.track.trackId)
        let call: RecordedCall
        if action.usesPicks {
            call = RecordedCall(
                next ? "addPickedNext" : "addPickedToQueue",
                "\(BridgeTrackList.release), \(ids)"
            )
        }
        else {
            call = RecordedCall(next ? "addNext" : "addToQueue", "\(ids)")
        }
        func seed(_ playback: FakePlayback) {
            playback.queueStatus.owe(.fake(hasUpNext: true))
            playback.upNext.owe([initial])
        }
        // The add badge hides 1.4 s after the add on this clock, which stands.
        // On the real clock a slow Mac draws that within the count of the
        // interaction's work, and a fast one after it.
        try await WindowAlbum.open(prepare: seed, debounceClock: ManualClock())
        { run, app in
            try await run.openQueue()
            try await run.openPage(of: PageAlbum.title)
            #expect(try run.upNext() == [initial.track.display.title])
            let perform = try await action.prepare(in: run)
            try await run.scoped(keyFocus: action.needsKeyFocus) {
                try await run.checkAlbumInteraction(
                    interaction,
                    call: call,
                    answer: {
                        let playback = app.handle.fakePlayback
                        playback.upNext.owe(rows)
                    },
                    perform
                )
            }
            #expect(try run.upNext() == rows.map(\.track.display.title))
        }
    }

}

extension AlbumPagePlaybackTests {
    private static func loading(_ track: BridgeListedTrack)
        -> BridgePlaybackValues
    {
        .fake(
            .loading(
                track: .prepared(track: .fake(track)),
                waitsOnStorage: false
            ),
            volume: 0.25
        )
    }

    private func owePlay(
        _ track: BridgeListedTrack,
        shuffled: Bool,
        usesPicks: Bool,
        to playback: FakePlayback,
        in run: GridWindow
    ) async throws {
        let now = BridgeNowPlayingTrack.fake(track)
        // Playing a release answers with the loading state itself.
        if usesPicks {
            playback.owePlaybackValues(Self.loading(track))
        }
        try await run.settled()
        playback.owePlaybackValues(
            .fake(.playing(track: now), volume: 0.25)
        )
        playback.timeline.owe(
            FakePlaybackState.timeline(of: now, positionMs: 0)
        )
        var status = BridgeQueueStatus.fake(
            hasContext: true,
            shuffled: shuffled,
            sourceTitle: PageAlbum.title
        )
        if usesPicks {
            status.context = BridgePlaybackContext(
                kind: .tracks,
                sourceTitle: nil
            )
            playback.upcoming = [
                BridgeQueueEntry(
                    entryId: "playing-from-3",
                    track: WindowAlbum.listedTracks[2]
                )
            ]
        }
        playback.queueStatus.owe(status)
    }

    private enum Action {
        case button
        case albumMenu(String)
        case doubleClick(Int)
        case trackMenu(Int, String)
        case pickedMenu(String)

        var usesPicks: Bool {
            if case .pickedMenu = self { return true }
            return false
        }

        /// Whether the action opens a menu, which takes the Mac's key focus.
        var needsKeyFocus: Bool {
            switch self {
            case .button, .doubleClick: false
            case .albumMenu, .trackMenu, .pickedMenu: true
            }
        }

        @MainActor
        func prepare(in run: GridWindow) async throws -> () async throws -> Void
        {
            switch self {
            case .button:
                let button = try run.pageControl("Play")
                let point = run.frame(of: button).center
                return { try await run.pressAndRelease(at: point) }
            case .albumMenu(let title):
                let button = try run.pageControl("Album options")
                return {
                    try run.click(centerOf: button)
                    try await run.chooseInMenu(title)
                }
            case .doubleClick(let index):
                let row = try await run.pageText(PageAlbum.tracks[index])
                return { try run.doubleClick(at: row.center) }
            case .trackMenu(let index, let title):
                let row = try await run.pageText(PageAlbum.tracks[index])
                return { try await choose(title, from: row, in: run) }
            case .pickedMenu(let title):
                try await run.pick([
                    PageAlbum.tracks[2], PageAlbum.tracks[1],
                ])
                let row = try await run.pageText(PageAlbum.tracks[2])
                return { try await choose(title, from: row, in: run) }
            }
        }

        @MainActor
        private func choose(
            _ title: String,
            from row: CGRect,
            in run: GridWindow
        ) async throws {
            try run.rightClick(at: row.center)
            try await run.chooseInMenu(title)
        }
    }
}

extension GridWindow {
    /// Runs `body` in a key focus scope when its steps need the Mac's key
    /// focus.
    fileprivate func scoped(
        keyFocus: Bool,
        _ body: () async throws -> Void
    ) async throws {
        if keyFocus {
            try await withKeyFocus(body)
        }
        else {
            try await body()
        }
    }
}
