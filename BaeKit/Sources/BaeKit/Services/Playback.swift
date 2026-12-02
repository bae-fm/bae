import Foundation

/// Playback transport — commands the now-playing track stream.
/// Narrow subset of `AppHandle` covering play/pause, seek, volume,
/// repeat mode, the "play this release" trigger, and the pause-between-sides
/// preference. Views that drive transport take this instead of the full
/// `AppService`.
public final class Playback: Sendable, Observable {
    public let pause: @Sendable () -> Void
    public let resume: @Sendable () -> Void
    /// Stop a running side-pause countdown and stay paused at the boundary.
    /// Play still starts the next side.
    public let cancelSidePauseCountdown: @Sendable () -> Void
    public let nextTrack: @Sendable () -> Void
    public let previousTrack: @Sendable () -> Void
    public let seekByRatio: @Sendable (_ ratio: Double) -> Void
    /// Set the level where a volume drag ends, and return once playback
    /// stores that level, so the slider can show the dragged level until then.
    public let setVolume: @Sendable (_ volume: Float) async throws -> Void
    /// Move the output to the level a volume drag is at, storing nothing.
    public let setVolumeLive: @Sendable (_ volume: Float) -> Void
    public let setMuted: @Sendable (_ muted: Bool) -> Void
    /// Set the repeat mode to an absolute value. Every caller sends the mode it
    /// wants; a cycling button passes `mode.next` computed from what it renders.
    public let setRepeatMode: @Sendable (_ mode: BridgeRepeatMode) -> Void
    /// Play a release from a track, from its first track, or shuffled. What
    /// the play did shows on the app's error surface when it has a line: the
    /// release holds no tracks, or the track to start from is gone.
    public let playRelease:
        @Sendable (
            _ releaseId: String, _ startTrackId: String?, _ shuffle: Bool
        ) -> Void
    /// Play several releases as one context, concatenated in the given order.
    /// A single release behaves exactly like `playRelease`; core leaves out
    /// any release without tracks, and the line says how many.
    public let playReleases: @Sendable (_ releaseIds: [String]) -> Void
    /// Play the tracks a person picked, `trackIds` in no order: core plays
    /// them in the order their release lists them, from the first the
    /// library holds, and says nothing of the picks the library lacks. What
    /// the play did shows on the app's error surface when it has a line: none
    /// of the picks is a track the library holds.
    public let playPickedTracks: @Sendable (_ trackIds: [String]) -> Void
    /// Play the tracks `trackIds` in that order, from the one at
    /// `startIndex`. What the play did shows on the app's error surface when
    /// it has a line: none of the tracks is one the library holds.
    public let playTracks:
        @Sendable (_ trackIds: [String], _ startIndex: UInt32) -> Void
    /// Play a playlist's tracks in its order, from the entry `startPositionId`
    /// names or from the first, or shuffled. What the play did shows on the app's error
    /// surface when it has a line: the playlist holds nothing, or the entry
    /// to start from is gone.
    public let playPlaylist:
        @Sendable (
            _ playlistId: String, _ startPositionId: String?, _ shuffle: Bool
        ) -> Void
    /// Play the whole library in a freshly seeded shuffle. An empty library
    /// plays nothing, and the line says so.
    public let playLibraryShuffled: @Sendable () -> Void
    public let setPauseBetweenSides:
        @Sendable (_ enabled: Bool) async throws -> Void
    public let setSidePauseCountdown:
        @Sendable (_ countdown: BridgeSidePauseCountdown) async throws -> Void
    /// How this device's playback evens out loudness. The track playing and
    /// the one staged after it change gain at once.
    public let setLoudness:
        @Sendable (_ loudness: BridgeLoudness) async throws -> Void
    /// Whether the seek bar's leading label counts down the time remaining.
    /// A per-device preference, a column of this device's `preferences` row,
    /// so the bar writes it here rather than to a local store, and reads it
    /// back off the config mirror.
    public let setShowRemainingTime:
        @Sendable (_ enabled: Bool) async throws -> Void
    /// The person dismissed the failure alert: ask core to clear the failure
    /// that the `playback_now` row holds.
    public let dismissFailure: @Sendable () async throws -> Void

    public init(
        pause: @escaping @Sendable () -> Void = {},
        resume: @escaping @Sendable () -> Void = {},
        cancelSidePauseCountdown: @escaping @Sendable () -> Void = {},
        nextTrack: @escaping @Sendable () -> Void = {},
        previousTrack: @escaping @Sendable () -> Void = {},
        seekByRatio: @escaping @Sendable (Double) -> Void = { _ in },
        setVolume: @escaping @Sendable (Float) async throws -> Void = { _ in },
        setVolumeLive: @escaping @Sendable (Float) -> Void = { _ in },
        setMuted: @escaping @Sendable (Bool) -> Void = { _ in },
        setRepeatMode: @escaping @Sendable (BridgeRepeatMode) -> Void = {
            _ in
        },
        playRelease: @escaping @Sendable (String, String?, Bool) -> Void = {
            _,
            _,
            _ in
        },
        playReleases: @escaping @Sendable ([String]) -> Void = { _ in },
        playPickedTracks: @escaping @Sendable ([String]) -> Void = { _ in },
        playTracks: @escaping @Sendable ([String], UInt32) -> Void = { _, _ in
        },
        playPlaylist: @escaping @Sendable (String, String?, Bool) -> Void = {
            _,
            _,
            _ in
        },
        playLibraryShuffled: @escaping @Sendable () -> Void = {},
        setPauseBetweenSides: @escaping @Sendable (Bool) async throws -> Void =
            {
                _ in
            },
        setSidePauseCountdown:
            @escaping @Sendable (BridgeSidePauseCountdown) async throws -> Void =
            {
                _ in
            },
        setLoudness: @escaping @Sendable (BridgeLoudness) async throws -> Void =
            { _ in },
        setShowRemainingTime: @escaping @Sendable (Bool) async throws -> Void =
            {
                _ in
            },
        dismissFailure: @escaping @Sendable () async throws -> Void = {}
    ) {
        self.pause = pause
        self.resume = resume
        self.cancelSidePauseCountdown = cancelSidePauseCountdown
        self.nextTrack = nextTrack
        self.previousTrack = previousTrack
        self.seekByRatio = seekByRatio
        self.setVolume = setVolume
        self.setVolumeLive = setVolumeLive
        self.setMuted = setMuted
        self.setRepeatMode = setRepeatMode
        self.playRelease = playRelease
        self.playReleases = playReleases
        self.playPickedTracks = playPickedTracks
        self.playTracks = playTracks
        self.playPlaylist = playPlaylist
        self.playLibraryShuffled = playLibraryShuffled
        self.setPauseBetweenSides = setPauseBetweenSides
        self.setSidePauseCountdown = setSidePauseCountdown
        self.setLoudness = setLoudness
        self.setShowRemainingTime = setShowRemainingTime
        self.dismissFailure = dismissFailure
    }

    // swiftlint:disable function_body_length
    /// Transport over `handle`. A play's outcome or failure that has a line
    /// goes to `show`, as does why a repeat mode change failed.
    public convenience init(
        handle: any AppHandleProtocol,
        show: @escaping @MainActor @Sendable (DisplayError) -> Void
    ) {
        self.init(
            pause: { handle.pause() },
            resume: { handle.resume() },
            cancelSidePauseCountdown: { handle.cancelSidePauseCountdown() },
            nextTrack: { handle.nextTrack() },
            previousTrack: { handle.previousTrack() },
            seekByRatio: { handle.seekByRatio(ratio: $0) },
            setVolume: { try await handle.setVolume(volume: $0) },
            setVolumeLive: { handle.setVolumeLive(volume: $0) },
            setMuted: { handle.setMuted(muted: $0) },
            setRepeatMode: { mode in
                answerCommand(show) {
                    try await handle.setRepeatMode(mode: mode)
                }
            },
            playRelease: { releaseId, startTrackId, shuffle in
                Self.answer(show) {
                    try await handle.playRelease(
                        releaseId: releaseId,
                        startTrackId: startTrackId,
                        shuffle: shuffle
                    )
                }
            },
            playReleases: { releaseIds in
                Self.answer(show) {
                    try await handle.playReleases(releaseIds: releaseIds)
                }
            },
            playPickedTracks: { trackIds in
                Self.answer(show) {
                    try await handle.playPickedTracks(trackIds: trackIds)
                }
            },
            playTracks: { trackIds, startIndex in
                Self.answer(show) {
                    try await handle.playTracks(
                        trackIds: trackIds,
                        startIndex: startIndex
                    )
                }
            },
            playPlaylist: { playlistId, startPositionId, shuffle in
                Self.answer(show) {
                    try await handle.playPlaylist(
                        playlistId: playlistId,
                        startPositionId: startPositionId,
                        shuffle: shuffle
                    )
                }
            },
            playLibraryShuffled: {
                Self.answer(show) { try await handle.playLibraryShuffled() }
            },
            setPauseBetweenSides: {
                try await handle.setPauseBetweenSides(enabled: $0)
            },
            setSidePauseCountdown: {
                try await handle.setSidePauseCountdown(countdown: $0)
            },
            setLoudness: {
                try await handle.setLoudness(loudness: $0)
            },
            setShowRemainingTime: {
                try await handle.setShowRemainingTime(enabled: $0)
            },
            dismissFailure: { try await handle.dismissPlaybackFailure() }
        )
    }
    // swiftlint:enable function_body_length

    /// Run `play` and show what it did, or why it couldn't say: a play
    /// that played everything it named shows nothing.
    private static func answer(
        _ show: @escaping @MainActor @Sendable (DisplayError) -> Void,
        _ play: @escaping @Sendable () async throws -> BridgePlayOutcome
    ) {
        Task { @MainActor in
            do {
                if let shown = try await play().shown {
                    show(shown)
                }
            }
            catch {
                if let shown = DisplayError(error) {
                    show(shown)
                }
            }
        }
    }

    #if DEBUG
        // periphery:ignore
        public static func stub() -> Playback { Playback() }
    #endif
}

extension Playback {
    /// Send the absolute transport command for a play/pause press: pause
    /// while playing or loading (the transport shows the pause glyph through
    /// a load), resume while paused, nothing while stopped — there is no
    /// track to act on, and `resume` would also tear down an active import
    /// shot.
    public func playPause(for nowPlaying: BridgePlaybackValueState) {
        switch nowPlaying {
        case .playing, .loading:
            pause()
        case .paused:
            resume()
        case .stopped:
            break
        }
    }
}

extension Playback {
    /// Answer the side/disc pause prompt. An unchecked pause-between-sides box
    /// turns the setting off; a checked one leaves it as it is. Play starts the
    /// next side now; Close stays paused and stops any countdown, so the next
    /// side waits for Play. Either happens even when the setting write fails —
    /// the failure is thrown after, for the caller to show.
    public func answerSidePausePrompt(keepPausing: Bool, play: Bool)
        async throws
    {
        var writeError: (any Error)?
        if !keepPausing {
            do {
                try await setPauseBetweenSides(false)
            }
            catch {
                writeError = error
            }
        }
        if play {
            resume()
        }
        else {
            cancelSidePauseCountdown()
        }
        if let writeError {
            throw writeError
        }
    }
}
