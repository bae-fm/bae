import BaeKit
import MediaPlayer
import os.log

private let logger = Logger.bae("MediaControlService")

/// The live transport targets a registered command set dispatches to. Weak
/// so the service (process-global command center) doesn't keep a torn-down
/// library's playback graph alive.
final class ActiveMediaSession {
    weak var playback: Playback?
    weak var playbackStore: PlaybackStore?
    #if os(macOS)
        weak var previewAudio: PreviewAudio?
    #endif

    init(playback: Playback, playbackStore: PlaybackStore) {
        self.playback = playback
        self.playbackStore = playbackStore
    }
}

/// The two remote commands that set the state asked for, as opposed to
/// toggling it.
public enum RemotePlayPause: Sendable {
    case play
    case pause
}

/// A transport command from the system's Now Playing controls, which goes to
/// whatever owns Now Playing.
enum RemoteTransport {
    case set(RemotePlayPause)
    case toggle
    case next
    case previous
}

extension MediaControlService {
    // MARK: - Session lifecycle

    #if os(macOS)
        /// Bind the command center to a library's transport graph and
        /// register the remote commands, which go to the import preview
        /// while it owns Now Playing and to the library otherwise.
        public func activate(
            playback: Playback,
            previewAudio: PreviewAudio,
            playbackStore: PlaybackStore
        ) {
            let session = ActiveMediaSession(
                playback: playback,
                playbackStore: playbackStore
            )
            session.previewAudio = previewAudio
            activate(session)
        }
    #else
        /// Bind the command center to a library's transport graph and
        /// register the remote commands, which go to the library.
        public func activate(playback: Playback, playbackStore: PlaybackStore) {
            activate(
                ActiveMediaSession(
                    playback: playback,
                    playbackStore: playbackStore
                )
            )
        }
    #endif

    private func activate(_ session: ActiveMediaSession) {
        activeSession = session
        registerTransportCommands(
            center: MPRemoteCommandCenter.shared(),
            actions: TransportActions(
                play: { [weak self] in
                    self?.perform(.play) ?? .noActionableNowPlayingItem
                },
                pause: { [weak self] in
                    self?.perform(.pause) ?? .noActionableNowPlayingItem
                },
                toggle: { [weak self] in
                    self?.handle(.toggle) ?? .noActionableNowPlayingItem
                },
                next: { [weak self] in
                    self?.handle(.next) ?? .noActionableNowPlayingItem
                },
                previous: { [weak self] in
                    self?.handle(.previous) ?? .noActionableNowPlayingItem
                },
                seek: { [weak self] positionTime in
                    self?.handleSeek(positionTime: positionTime)
                        ?? .noActionableNowPlayingItem
                }
            )
        )
    }

    public func deactivate(playbackStore: PlaybackStore) {
        guard let activeSession else {
            logger.error("Media controls deactivated without an active session")
            return
        }
        guard activeSession.playbackStore === playbackStore else {
            logger.error("Media controls deactivated for a non-current session")
            return
        }
        self.activeSession = nil
        clearNowPlaying()
    }

    /// What a remote Play or Pause does: set the preview's state while a
    /// preview owns Now Playing, else resume or pause the library. Public
    /// because the system's handler cannot be fired from a test; the
    /// handler is this call.
    public func perform(_ command: RemotePlayPause)
        -> MPRemoteCommandHandlerStatus
    {
        handle(.set(command))
    }

    private func handle(_ command: RemoteTransport)
        -> MPRemoteCommandHandlerStatus
    {
        guard let activeSession,
            let playback = activeSession.playback,
            let playbackStore = activeSession.playbackStore
        else {
            return .noActionableNowPlayingItem
        }
        #if os(macOS)
            if isShowingPreview {
                guard let previewAudio = activeSession.previewAudio else {
                    return .noActionableNowPlayingItem
                }
                previewAudio.apply(command, isPlaying: rate > 0)
                return .success
            }
        #endif
        switch command {
        case .set(.play): playback.resume()
        case .set(.pause): playback.pause()
        case .toggle: playback.playPause(for: playbackStore.nowPlaying)
        case .next: playback.nextTrack()
        case .previous: playback.previousTrack()
        }
        return .success
    }

    private func handleSeek(positionTime: TimeInterval)
        -> MPRemoteCommandHandlerStatus
    {
        guard let activeSession, let playback = activeSession.playback else {
            return .noActionableNowPlayingItem
        }
        #if os(macOS)
            if isShowingPreview {
                guard let previewAudio = activeSession.previewAudio else {
                    return .noActionableNowPlayingItem
                }
                guard let ratio = scrubRatio(for: positionTime) else {
                    return .commandFailed
                }
                previewAudio.previewSeekByRatio(ratio)
                return .success
            }
        #endif
        return handleScrub(
            positionTime: positionTime,
            seekByRatio: playback.seekByRatio
        )
    }
}
