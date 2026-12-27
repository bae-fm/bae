import BaeKit
import MediaPlayer
import Testing

@testable import BaeKitServices
@testable import ShotsHarness
@testable import baeTestSupport

/// Exercises the macOS-facing parts of the shared `MediaControlService` — the
/// import-preview session and the scrubber, which is enabled only while a track
/// duration is known. These read and write process-global singletons (Now
/// Playing info + remote command center), so the suite is serialized and each
/// test resets state on exit.
@MainActor
@Suite("MediaControlService", .serialized)
struct MediaControlServiceTests {
    private var scrubberEnabled: Bool {
        MPRemoteCommandCenter.shared().changePlaybackPositionCommand.isEnabled
    }

    @Test("preview owns Now Playing only while active")
    func previewOwnsNowPlayingOnlyWhileActive() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: true),
            images: noArt
        )
        #expect(
            infoCenter.nowPlayingInfo?[MPMediaItemPropertyTitle] as? String
                == "Preview Track.flac"
        )

        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )

        #expect(
            infoCenter.nowPlayingInfo?[MPMediaItemPropertyTitle] as? String
                == "Track Title"
        )
    }

    @Test("an unknown duration drops the length and disables the scrubber")
    func unknownDurationDisablesScrubber() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = [:]
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.updatePosition(
            positionMs: 5_000,
            durationMs: 60_000,
            moving: true
        )
        #expect(scrubberEnabled)

        // Core reports no duration when the track's length is unknown; the
        // scrubber must go away so a drag can't map onto a missing timeline.
        service.updatePosition(positionMs: 6_000, durationMs: nil, moving: true)

        let info = infoCenter.nowPlayingInfo
        #expect(
            info?[MPNowPlayingInfoPropertyElapsedPlaybackTime] as? Double == 6.0
        )
        #expect(info?[MPMediaItemPropertyPlaybackDuration] == nil)
        #expect(!scrubberEnabled)
    }

    @Test("a preview started after a clear re-enables the scrubber")
    func previewAfterClearReenablesScrubber() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = [:]
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        // Enable the scrubber, then clear — `clearNowPlaying` disables it. A
        // preview started afterwards, with its always-known duration, must turn
        // it back on, or preview scrubbing would stay disabled.
        service.updatePosition(
            positionMs: 1_000,
            durationMs: 60_000,
            moving: true
        )
        #expect(scrubberEnabled)
        service.clearNowPlaying()
        #expect(!scrubberEnabled)

        service.applyMedia(
            previewMedia(durationMs: 90_000, isPlaying: true),
            images: noArt
        )
        #expect(scrubberEnabled)
    }

    @Test(
        "a position that comes before its track's values shows with the track"
    )
    func positionBeforeItsTrackShowsWithTheTrack() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        service.applyTimeline(
            libraryTimeline(trackId: "track-2", positionMs: 30_000)
        )
        #expect(elapsedSeconds == nil)

        service.applyMedia(
            .library(state: playingState(trackId: "track-2")),
            images: noArt
        )
        #expect(elapsedSeconds == 30.0)
    }

    @Test("pausing a preview keeps its elapsed time")
    func pausingAPreviewKeepsItsElapsedTime() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: true),
            images: noArt
        )
        service.applyTimeline(
            previewTimeline(target: previewTarget, positionMs: 45_000)
        )
        #expect(elapsedSeconds == 45.0)

        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: false),
            images: noArt
        )
        #expect(elapsedSeconds == 45.0)
        #expect(
            infoCenter.nowPlayingInfo?[MPNowPlayingInfoPropertyPlaybackRate]
                as? Double == 0.0
        )
    }

    @Test("another clip's position is not shown on a preview")
    func anotherClipsPositionIsNotShown() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: true),
            images: noArt
        )
        service.applyTimeline(
            previewTimeline(
                target: BridgePreviewTarget(
                    path: Data("/tmp/Other Track.flac".utf8),
                    name: "Other Track.flac",
                    startSample: 0,
                    endSample: nil
                ),
                positionMs: 45_000
            )
        )
        #expect(elapsedSeconds == nil)
    }

    @Test("each line core's timeline tells is written")
    func eachLineIsWritten() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        service.applyTimeline(
            libraryTimeline(trackId: "track-1", positionMs: 10_000)
        )
        #expect(elapsedSeconds == 10.0)

        // The system moves the elapsed time on; a write in between carries
        // it where the line is.
        clock.advance(ms: 200)
        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        #expect(elapsedSeconds == 10.0)

        clock.advance(ms: 200)
        service.applyTimeline(
            libraryTimeline(trackId: "track-1", positionMs: 4_000, atMs: 400)
        )
        #expect(elapsedSeconds == 4.0)

        // A line is written where it is when it is shown, past its moment.
        clock.advance(ms: 500)
        service.applyTimeline(
            libraryTimeline(trackId: "track-1", positionMs: 8_000, atMs: 400)
        )
        #expect(elapsedSeconds == 8.5)
    }

    /// Through a pregap core's line stands at the track's start while the
    /// track plays; Now Playing's elapsed time stands with it, and moves on
    /// from the line that starts the track.
    @Test("a pregap's elapsed time stands until the track starts")
    func aPregapStandsUntilTheTrackStarts() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        service.applyTimeline(
            libraryTimeline(trackId: "track-1", positionMs: 0, moving: false)
        )
        #expect(elapsedSeconds == 0.0)
        #expect(playbackRate == 0.0)

        // A write while the pregap plays keeps it at the start.
        clock.advance(ms: 1_500)
        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        #expect(elapsedSeconds == 0.0)

        clock.advance(ms: 1_500)
        service.applyTimeline(
            libraryTimeline(trackId: "track-1", positionMs: 0, atMs: 3_000)
        )
        #expect(elapsedSeconds == 0.0)
        #expect(playbackRate == 1.0)
    }

}

extension MediaControlServiceTests {
    @Test("pausing writes the elapsed time where playback paused")
    func pausingWritesTheElapsedTimeWherePlaybackPaused() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        service.applyTimeline(
            libraryTimeline(trackId: "track-1", positionMs: 10_000)
        )

        clock.advance(ms: 2_000)
        service.applyMedia(
            .library(state: pausedState(trackId: "track-1")),
            images: noArt
        )
        #expect(elapsedSeconds == 12.0)
        #expect(
            infoCenter.nowPlayingInfo?[MPNowPlayingInfoPropertyPlaybackRate]
                as? Double == 0.0
        )
    }

    /// The system's handler cannot be fired from a test; it is a call to
    /// `perform`, which this exercises.
    @Test(
        "a remote Pause or Play sets a preview's state, and pauses or resumes the library"
    )
    func remotePauseAndPlaySetTheStateAsked() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let calls = RemoteCalls()
        let playbackStore = PlaybackStore()
        let playback = Playback(
            pause: { calls.add("pause") },
            resume: { calls.add("resume") }
        )
        let previewAudio = PreviewAudio(
            previewSetPaused: { calls.add("setPaused(\($0))") }
        )
        let service = MediaControlService(now: TestClock().now)
        service.activate(
            playback: playback,
            previewAudio: previewAudio,
            playbackStore: playbackStore
        )
        defer { service.deactivate(playbackStore: playbackStore) }

        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: false),
            images: noArt
        )
        _ = service.perform(.pause)
        _ = service.perform(.pause)
        _ = service.perform(.play)
        #expect(
            calls.all == [
                "setPaused(true)", "setPaused(true)", "setPaused(false)",
            ],
            "a Pause on a paused preview asks for paused again, never a toggle"
        )

        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        _ = service.perform(.pause)
        _ = service.perform(.play)
        #expect(calls.all.suffix(2) == ["pause", "resume"])
    }

    /// macOS calls the seek command's handler only while its command is
    /// current, so no seek of the library track can arrive here late.
    @Test(
        "a library cover that arrives after a preview took over does not show"
    )
    func aReplacedCoverAndAnOldSeekCannotReachANewPreview() async throws {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let (asks, ask) = AsyncStream.makeStream(of: Void.self)
        let (answers, answer) = AsyncStream.makeStream(of: Void.self)
        let images = ImageStore(fetchLibraryImageBytes: { _, _ in
            ask.yield(())
            for await _ in answers { break }
            return bytes
        })
        let service = MediaControlService(now: TestClock().now)

        service.applyMedia(
            .library(
                state: .playing(
                    track: nowPlayingTrack(
                        trackId: "track-1",
                        coverImage: BridgeImageRef(
                            id: "release-1",
                            version: "1",
                            imageType: .cover
                        )
                    )
                )
            ),
            images: images
        )
        var asked = asks.makeAsyncIterator()
        _ = await asked.next()
        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: true),
            images: images
        )
        answer.yield(())
        await service.artworkTask.latest?.value

        #expect(infoCenter.nowPlayingInfo?[MPMediaItemPropertyArtwork] == nil)
    }

    /// Core holds a seek ratio to 0 to 1, so a ratio past 1 goes to the end.
    @Test("a seek past a preview's end reaches core as it is")
    func aSeekPastAPreviewsEndReachesCoreAsItIs() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let calls = RemoteCalls()
        let playbackStore = PlaybackStore()
        let playback = Playback()
        let previewAudio = PreviewAudio(
            previewSeekByRatio: { calls.add("seekByRatio(\($0))") }
        )
        let service = MediaControlService(now: TestClock().now)
        service.activate(
            playback: playback,
            previewAudio: previewAudio,
            playbackStore: playbackStore
        )
        defer { service.deactivate(playbackStore: playbackStore) }

        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: true),
            images: noArt
        )
        _ = service.handleSeek(positionTime: 130)

        #expect(calls.all == ["seekByRatio(\(130.0 / 120.0))"])
    }

    @Test(
        "Next during a preview ends the preview, and the Next after it goes to the library"
    )
    func previewSkipStopsThePreviewBeforeALaterLibrarySkip() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let calls = RemoteCalls()
        let playbackStore = PlaybackStore()
        let playback = Playback(nextTrack: { calls.add("nextTrack") })
        let previewAudio = PreviewAudio(
            previewStop: { calls.add("previewStop") }
        )
        let service = MediaControlService(now: TestClock().now)
        service.activate(
            playback: playback,
            previewAudio: previewAudio,
            playbackStore: playbackStore
        )
        defer { service.deactivate(playbackStore: playbackStore) }

        service.applyMedia(
            previewMedia(durationMs: 120_000, isPlaying: true),
            images: noArt
        )
        _ = service.handle(.next)
        #expect(calls.all == ["previewStop"])

        // Core's media controls show the library once the preview has ended.
        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        _ = service.handle(.next)
        #expect(calls.all == ["previewStop", "nextTrack"])
    }

    @Test("Now Playing's artwork is the image store's picture of the cover")
    func artworkComesFromTheImageStore() async throws {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let fetches = Counter()
        let images = ImageStore(fetchLibraryImageBytes: { _, _ in
            fetches.increment()
            return bytes
        })
        let cover = BridgeImageRef(
            id: "release-1",
            version: "1",
            imageType: .cover
        )
        let wrote = Wait.Notice(MediaControlService.didWriteNowPlaying, of: nil)
        var artwork: Any? {
            infoCenter.nowPlayingInfo?[MPMediaItemPropertyArtwork]
        }

        let first = MediaControlService(now: TestClock().now)
        first.applyMedia(
            .library(
                state: .playing(
                    track: nowPlayingTrack(
                        trackId: "track-1",
                        coverImage: cover
                    )
                )
            ),
            images: images
        )
        try await Wait.until(notices: [wrote]) { artwork != nil }
        #expect(fetches.count == 1)

        // Another Now Playing writer for the same cover draws it from the
        // store's cache.
        infoCenter.nowPlayingInfo = nil
        let second = MediaControlService(now: TestClock().now)
        second.applyMedia(
            .library(
                state: .playing(
                    track: nowPlayingTrack(
                        trackId: "track-1",
                        coverImage: cover
                    )
                )
            ),
            images: images
        )
        try await Wait.until(notices: [wrote]) { artwork != nil }
        #expect(fetches.count == 1)
    }
}

extension MediaControlServiceTests {
    /// Core tells the line and the value that says the track loads on separate
    /// reads, so the line of a reload can arrive first. Core tells that line
    /// once.
    @Test("a reload's line can arrive before the value that says it loads")
    func aReloadsLineCanArriveBeforeTheValueThatSaysItLoads() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            .library(state: pausedState(trackId: "track-1")),
            images: noArt
        )
        service.applyTimeline(
            libraryTimeline(
                trackId: "track-1",
                positionMs: 60_000,
                moving: false
            )
        )
        clock.advance(ms: 1_000)
        service.applyMedia(
            .library(state: loadingState(trackId: "track-1")),
            images: noArt
        )

        #expect(elapsedSeconds == 60.0)
    }

    /// A track stopped and played again: the new play's line can arrive before
    /// the value that says playback stopped.
    @Test(
        "a new play's line can arrive before the value that says playback stopped"
    )
    func aNewPlaysLineCanArriveBeforeTheValueThatSaysPlaybackStopped() {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let clock = TestClock()
        let service = MediaControlService(
            now: clock.now,
            wallNow: clock.wallNow
        )

        service.applyMedia(
            .library(state: playingState(trackId: "track-1")),
            images: noArt
        )
        service.applyTimeline(
            libraryTimeline(trackId: "track-1", positionMs: 60_000)
        )
        clock.advance(ms: 1_000)
        service.applyTimeline(
            libraryTimeline(
                trackId: "track-1",
                positionMs: 0,
                moving: false,
                atMs: 1_000
            )
        )
        service.applyMedia(.library(state: .stopped), images: noArt)
        service.applyMedia(
            .library(state: loadingState(trackId: "track-1")),
            images: noArt
        )

        #expect(elapsedSeconds == 0.0)
    }

    /// The system's media controls show the track with no picture.
    @Test("a cover that cannot be read leaves Now Playing with no picture")
    func aCoverThatCannotBeReadIsNoMediaSessionError() async throws {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let images = ImageStore(fetchLibraryImageBytes: { _, _ in
            throw CoverRefused()
        })
        let service = MediaControlService(now: TestClock().now)

        service.applyMedia(
            .library(
                state: .playing(
                    track: nowPlayingTrack(
                        trackId: "track-1",
                        coverImage: BridgeImageRef(
                            id: "release-1",
                            version: "1",
                            imageType: .cover
                        )
                    )
                )
            ),
            images: images
        )
        await service.artworkTask.latest?.value

        #expect(
            infoCenter.nowPlayingInfo?[MPMediaItemPropertyTitle] as? String
                == "Track Title"
        )
        #expect(infoCenter.nowPlayingInfo?[MPMediaItemPropertyArtwork] == nil)
    }
}

private struct CoverRefused: Error {}

private func loadingState(trackId: String) -> BridgePlaybackValueState {
    .loading(
        track: .prepared(track: nowPlayingTrack(trackId: trackId)),
        waitsOnStorage: false
    )
}

/// A clock that moves only when a test moves it, so the elapsed time Now
/// Playing is given can be compared exactly.
private final class TestClock: @unchecked Sendable {
    private var instant = ContinuousClock.now

    private var wall = Date(timeIntervalSince1970: TimeInterval(timelineAt))

    var now: @Sendable () -> ContinuousClock.Instant {
        { [self] in instant }
    }

    var wallNow: @Sendable () -> Date {
        { [self] in wall }
    }

    func advance(ms: Int) {
        instant += .milliseconds(ms)
        wall += Double(ms) / 1000
    }
}

private func pausedState(trackId: String) -> BridgePlaybackValueState {
    .paused(track: nowPlayingTrack(trackId: trackId), reason: .manual)
}

/// An image store that has no picture for any cover.
private let noArt = ImageStore()

private let previewTarget = BridgePreviewTarget(
    path: Data("/tmp/Preview Track.flac".utf8),
    name: "Preview Track.flac",
    startSample: 0,
    endSample: nil
)

private func playingState(trackId: String) -> BridgePlaybackValueState {
    .playing(track: nowPlayingTrack(trackId: trackId))
}

private func nowPlayingTrack(
    trackId: String,
    coverImage: BridgeImageRef? = nil
) -> BridgeNowPlayingTrack {
    BridgeNowPlayingTrack(
        track: BridgePlayingTrack(
            trackId: trackId,
            durationMs: 200_000
        ),
        display: .library(
            track: BridgeListedTrack(
                trackId: trackId,
                display: BridgeTrackDisplay(
                    title: "Track Title",
                    artistLine: .named("Artist Name"),
                    albumId: "album-1",
                    releaseId: "release-1",
                    albumTitle: "Album Title",
                    coverImage: coverImage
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

/// The wall-clock second a `TestClock` starts at.
private let timelineAt = 1_000_000

/// A library line that was at `positionMs` `atMs` after a `TestClock`
/// started.
private func libraryTimeline(
    trackId: String,
    positionMs: Int64,
    moving: Bool = true,
    atMs: Int64 = 0
) -> BridgePlaybackTimeline {
    BridgePlaybackTimeline(
        library: BridgeTimelinePoint(
            trackId: trackId,
            positionMs: positionMs,
            durationMs: 200_000,
            moving: moving,
            atMs: Int64(timelineAt) * 1000 + atMs,
            seeks: 0
        ),
        preview: nil
    )
}

private func previewTimeline(
    target: BridgePreviewTarget,
    positionMs: UInt64
) -> BridgePlaybackTimeline {
    BridgePlaybackTimeline(
        library: nil,
        preview: BridgePreviewTimelinePoint(
            target: target,
            positionMs: positionMs,
            durationMs: 120_000,
            moving: true,
            atMs: Int64(timelineAt) * 1000,
            seeks: 0
        )
    )
}

private var elapsedSeconds: Double? {
    MPNowPlayingInfoCenter.default().nowPlayingInfo?[
        MPNowPlayingInfoPropertyElapsedPlaybackTime
    ] as? Double
}

/// The rate the system moves Now Playing's elapsed time on at.
private var playbackRate: Double? {
    MPNowPlayingInfoCenter.default().nowPlayingInfo?[
        MPNowPlayingInfoPropertyPlaybackRate
    ] as? Double
}

/// What the media controls show of the preview of `previewTarget`.
private func previewMedia(durationMs: UInt64, isPlaying: Bool)
    -> BridgeMediaControlPlayback
{
    .preview(
        target: previewTarget,
        durationMs: durationMs,
        isPlaying: isPlaying
    )
}

/// The calls a test's transport closures received, in order.
private final class RemoteCalls: @unchecked Sendable {
    private let lock = NSLock()
    private var calls: [String] = []

    func add(_ call: String) {
        lock.withLock { calls.append(call) }
    }

    var all: [String] { lock.withLock { calls } }
}
