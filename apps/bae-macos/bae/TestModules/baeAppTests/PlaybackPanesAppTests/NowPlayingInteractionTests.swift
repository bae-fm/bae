import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import MacComponents
@testable import NowPlaying
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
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
            interaction: .resumeNowPlaying,
            command: "resume"
        )
    }

    @Test("Pause leaves the track showing and offers Play")
    func pauseShowsPlay() async throws {
        try await playPause(
            label: "Pause",
            interaction: .pauseNowPlaying,
            command: "pause"
        )
    }

    private func playPause(
        label: String,
        interaction: Interaction,
        command: String
    ) async throws {
        let playing = label == "Pause"
        try await Fixture.open(playing: playing) { playback, run in
            let button = try run.accessibleButton(label)
            run.window.layoutIfNeeded()
            try await run.checkPlaybackInteraction(
                interaction,
                calls: [RecordedCall(command)]
            ) {
                playback.oweNowPlaying(
                    Fixture.current,
                    playing: !playing,
                    volume: 0.25,
                    muted: false
                )
            } perform: {
                #expect(
                    AXUIElementPerformAction(button, kAXPressAction as CFString)
                        == .success
                )
            } shows: { () async throws in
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
            interaction: .nextTrack,
            to: Fixture.next
        )
    }

    @Test("Previous near the start shows the preceding track")
    func previousNearStartShowsPrecedingTrack() async throws {
        try await step(
            "Previous",
            command: "previousTrack",
            interaction: .previousTrack,
            to: Fixture.previous
        )
    }

    private func step(
        _ button: String,
        command: String,
        interaction: Interaction,
        to track: BridgeListedTrack
    ) async throws {
        let upcoming = [BridgeQueueEntry(entryId: "next", track: Fixture.next)]
        try await Fixture.open(positionMs: 1_000, upcoming: upcoming) {
            playback,
            run in
            let point = try run.middle(of: button)
            try await run.checkPlaybackInteraction(
                interaction,
                calls: [RecordedCall(command)]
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
            } shows: { () async throws in
                #expect(try run.isPlaying(track.display.title))
                #expect(try run.lists("0:00"))
            }
        }
    }

    @Test("Previous past three seconds restarts the paused track")
    func previousRestartsTheTrack() async throws {
        try await Fixture.open { playback, run in
            let point = try run.middle(of: "Previous")
            #expect(try run.lists("0:05"))
            try await run.checkPlaybackInteraction(
                .restartTrack,
                calls: [RecordedCall("previousTrack")]
            ) {
                playback.timeline.owe(Fixture.line(for: Fixture.current, at: 0))
            } perform: {
                try run.click(at: point)
            } shows: { () async throws in
                #expect(try run.isPlaying(Fixture.current.display.title))
                #expect(try run.lists("0:00"))
                #expect(try run.element(named: "Play", as: .button) != nil)
            }
        }
    }

    @Test("Dragging the seek bar moves the playback clock to the drop")
    func seekShowsTheDroppedPosition() async throws {
        try await Fixture.open { playback, run in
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
            try await run.checkPlaybackInteraction(.seekNowPlaying) {
                playback.timeline.owe(
                    Fixture.line(for: Fixture.current, at: 100_000, seeks: 1)
                )
            } perform: {
                try HostedInput.track(control, at: start, releasedAt: end)
                let call = try #require(
                    run.fake?.line.calls.all.last,
                    "the seek sends a core call"
                )
                #expect(call.name == "seekByRatio")
                let ratio = try #require(Double(call.arguments))
                #expect(abs(ratio - 0.5) < 0.01)
            } shows: { () async throws in
                #expect(try run.lists("1:40"))
            }
        }
    }

    @Test("Clicking the playing track reveals its row in the library")
    func goToNowPlayingRevealsTrack() async throws {
        try await Fixture.open { _, run in
            let title = Fixture.current.display.title
            let button = try #require(
                try run.element(
                    startingWith: "Now playing, \(title)",
                    as: .button
                )
            )
            let point = run.frame(of: button).center
            #expect(try !run.gridShows(title))
            try await run.checkPlaybackInteraction(
                .goToNowPlaying,
                perform: {
                    try run.click(at: point)
                },
                shows: { () async throws in
                    #expect(try run.gridShows(title))
                }
            )
        }
    }
}
