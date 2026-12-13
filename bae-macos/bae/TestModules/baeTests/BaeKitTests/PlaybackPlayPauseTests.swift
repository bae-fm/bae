import BaeKit
import BaeKitServices
import Foundation
import Testing

@testable import baeTestSupport

/// Pins the play/pause press mapping the deleted core `TogglePlayPause`
/// dispatched on the slot: playing or loading pauses, paused resumes, stopped
/// does nothing (no track to act on, and `resume` would tear down an active
/// import shot). The caller computes the absolute command from the
/// playback state it renders.
@Suite("Playback.playPause(for:)")
struct PlaybackPlayPauseTests {
    private static func track() -> BridgeNowPlayingTrack {
        BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: "track-1",
                durationMs: 180_000
            ),
            display: .library(
                track: BridgeListedTrack(
                    trackId: "track-1",
                    display: BridgeTrackDisplay(
                        title: "Track Title",
                        artistLine: .named("Artist Name"),
                        albumId: "album-1",
                        releaseId: "release-1",
                        albumTitle: "Album Title",
                        coverImage: nil
                    ),
                    durationClock: BridgeDurationClock(
                        negative: false,
                        hours: nil,
                        minutes: 0,
                        seconds: 0
                    ),
                    durationMs: 0,
                    rating: .hidden
                )
            )
        )
    }

    /// Returns the (pause, resume) call counts after one `playPause(for:)`.
    private static func dispatch(_ nowPlaying: BridgePlaybackValueState) -> (
        pause: Int, resume: Int
    ) {
        let pauses = Counter()
        let resumes = Counter()
        let playback = Playback(
            pause: { pauses.increment() },
            resume: { resumes.increment() }
        )
        playback.playPause(for: nowPlaying)
        return (pauses.count, resumes.count)
    }

    @Test("playing pauses")
    func playingPauses() {
        let counts = Self.dispatch(.playing(track: Self.track()))
        #expect(counts == (pause: 1, resume: 0))
    }

    @Test("loading pauses")
    func loadingPauses() {
        let counts = Self.dispatch(
            .loading(
                track: .prepared(track: Self.track()),
                waitsOnStorage: false
            )
        )
        #expect(counts == (pause: 1, resume: 0))
    }

    @Test("paused resumes")
    func pausedResumes() {
        let counts = Self.dispatch(
            .paused(track: Self.track(), reason: .manual)
        )
        #expect(counts == (pause: 0, resume: 1))
    }

    @Test("stopped does nothing")
    func stoppedDoesNothing() {
        let counts = Self.dispatch(.stopped)
        #expect(counts == (pause: 0, resume: 0))
    }
}
