import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacComponents
@testable import NowPlaying
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Now playing bar interactions", .serialized)
struct NowPlayingInteractionTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("Play resumes the track and offers Pause")
    func playShowsPause() async throws {
        try await playPause(
            label: "Play",
            interaction: .playback(.resumeNowPlaying),
            command: "resume"
        )
    }

    @Test("Pause leaves the track showing and offers Play")
    func pauseShowsPlay() async throws {
        try await playPause(
            label: "Pause",
            interaction: .playback(.pauseNowPlaying),
            command: "pause"
        )
    }

    private func playPause(
        label: String,
        interaction: Interaction,
        command: String
    ) async throws {
        let playing = label == "Pause"
        try await Fixture.open(playing: playing) { playback, run, line in
            let point = try run.middle(of: label)
            try await run.checkPlaybackInteraction(
                interaction,
                on: line,
                call: RecordedCall(command)
            ) {
                playback.oweNowPlaying(
                    Fixture.current,
                    playing: !playing,
                    volume: 0.25,
                    muted: false
                )
            } perform: {
                try await run.pressAndRelease(at: point)
            } shows: { () throws in
                #expect(try run.isPlaying(Fixture.current.display.title))
                #expect(
                    try run.element(
                        named: playing ? "Play" : "Pause",
                        as: .button
                    ) != nil
                )
            }
        }
    }

    @Test("Next shows the next track")
    func nextShowsNextTrack() async throws {
        try await step(
            "Next",
            command: "nextTrack",
            interaction: .playback(.nextTrack),
            to: Fixture.next
        )
    }

    @Test("Previous near the start shows the preceding track")
    func previousNearStartShowsPrecedingTrack() async throws {
        try await step(
            "Previous",
            command: "previousTrack",
            interaction: .playback(.previousTrack),
            to: Fixture.previous
        )
    }

    private func step(
        _ button: String,
        command: String,
        interaction: Interaction,
        to track: BridgeListedTrack
    ) async throws {
        let upcoming = [BridgeQueueEntry(entryId: "c3", track: Fixture.next)]
        try await Fixture.open(positionMs: 1_000, upcoming: upcoming) {
            playback,
            run,
            line in
            let point = try run.middle(of: button)
            try await run.checkPlaybackInteraction(
                interaction,
                on: line,
                call: RecordedCall(command)
            ) {
                playback.oweNowPlaying(
                    track,
                    playing: false,
                    volume: 0.25,
                    muted: false
                )
                playback.timeline.owe(Fixture.line(for: track, at: 0))
            } perform: {
                try run.click(at: point)
            } shows: { () throws in
                #expect(try run.isPlaying(track.display.title))
                #expect(try run.lists("0:00"))
            }
        }
    }

    @Test("Previous past three seconds restarts the paused track")
    func previousRestartsTheTrack() async throws {
        try await Fixture.open { playback, run, line in
            let point = try run.middle(of: "Previous")
            #expect(try run.lists("0:05"))
            try await run.checkPlaybackInteraction(
                .playback(.restartTrack),
                on: line,
                call: RecordedCall("previousTrack")
            ) {
                playback.timeline.owe(Fixture.line(for: Fixture.current, at: 0))
            } perform: {
                try run.click(at: point)
            } shows: { () throws in
                #expect(try run.isPlaying(Fixture.current.display.title))
                #expect(try run.lists("0:00"))
                #expect(try run.element(named: "Play", as: .button) != nil)
            }
        }
    }

    @Test("Dragging the seek bar moves the playback clock to the drop")
    func seekShowsTheDroppedPosition() async throws {
        try await Fixture.open { playback, run, line in
            let control = try #require(
                run.window.contentView?.firstDescendant(ofType: SeekSlider.self)
            )
            let track = control.trackRect
            let start = control.convert(
                CGPoint(x: track.minX + track.width / 4, y: track.midY),
                to: nil
            )
            let end = control.convert(
                CGPoint(x: track.midX, y: track.midY),
                to: nil
            )
            // The drag passes the drop, so that only the release can seek
            // there.
            let past = control.convert(
                CGPoint(x: track.minX + track.width * 3 / 4, y: track.midY),
                to: nil
            )
            let mark = line.calls.all.count
            let position = Int64(Fixture.current.durationMs / 2)
            try await run.checkPlaybackInteraction(
                .playback(.seekNowPlaying),
                on: line
            ) {
                playback.timeline.owe(
                    Fixture.line(for: Fixture.current, at: position, seeks: 1)
                )
            } perform: {
                try HostedInput.track(
                    in: run.window,
                    at: start,
                    draggedTo: past,
                    releasedAt: end
                )
            } shows: { () throws in
                let seeks = line.calls.all.dropFirst(mark)
                    .filter { $0.name == "seekByRatio" }
                #expect(seeks.count == 1)
                let seek = try #require(seeks.first)
                let ratio = try #require(Double(seek.arguments))
                #expect(abs(ratio - 0.5) < 0.01)
                #expect(try run.lists("1:30"))
            }
        }
    }

    @Test("Clicking the playing track asks the library to show its row")
    func goToNowPlayingRevealsTrack() async throws {
        try await Fixture.open { _, run, line in
            let title = Fixture.current.display.title
            let button = try #require(
                try run.element(
                    startingWith: "Now playing, \(title)",
                    as: .button
                )
            )
            let point = run.frame(of: button).center
            #expect(run.target.uiStore.selectedAlbumId == nil)
            let reveals = RecordedReveals(of: run.target.uiStore)
            try await run.checkPlaybackInteraction(
                .playback(.goToNowPlaying),
                on: line,
                perform: {
                    try run.click(at: point)
                },
                shows: {
                    try await Fixture.expectRevealed(by: reveals, in: run)
                }
            )
        }
    }
}
