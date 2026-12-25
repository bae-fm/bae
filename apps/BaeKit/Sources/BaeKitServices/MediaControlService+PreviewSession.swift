import BaeKit

#if os(macOS)
    import MediaPlayer

    extension PreviewAudio {
        /// What a remote transport command does to the preview while it owns
        /// Now Playing: Play and Pause set its state, a toggle asks for the
        /// opposite of what Now Playing shows (`isPlaying`), and next and
        /// previous stop it.
        func apply(_ command: RemoteTransport, isPlaying: Bool) {
            switch command {
            case .set(let playPause): previewSetPaused(playPause == .pause)
            case .toggle: previewSetPaused(isPlaying)
            case .next, .previous: previewStop()
            }
        }
    }

    extension MediaControlService {
        // MARK: - Preview Now Playing

        func updatePreviewNowPlaying(
            target: BridgePreviewTarget,
            durationMs: UInt64,
            isPlaying: Bool
        ) {
            setPreviewNowPlaying(
                target: target,
                durationMs: durationMs,
                playbackRate: isPlaying ? 1.0 : 0.0
            )
        }

        /// Set Now Playing's elapsed time to the preview's `positionMs`, from
        /// which the system moves it forward at the shown rate while the line
        /// `moving`.
        func updatePreviewPosition(positionMs: UInt64, moving: Bool) {
            let infoCenter = MPNowPlayingInfoCenter.default()
            guard let info = infoCenter.nowPlayingInfo else {
                return
            }
            lineMoves = moving
            anchor = ElapsedAnchor(
                positionMs: positionMs,
                rate: moving ? rate : 0,
                at: now()
            )
            publish(info, on: infoCenter)
        }

        /// Pushes the Now Playing info for a preview clip, unless it shows that
        /// clip at that rate already. `playbackRate` is 1.0 playing, 0.0 paused.
        /// The same clip at a new rate keeps its elapsed time moving from where
        /// it is now; another clip waits for its first position.
        private func setPreviewNowPlaying(
            target: BridgePreviewTarget,
            durationMs: UInt64,
            playbackRate: Double
        ) {
            if case .preview(let shownTarget) = shown, shownTarget == target {
                guard
                    playbackRate != rate || durationMs != currentDurationMs
                else {
                    return
                }
                anchor = anchor?
                    .rebased(
                        rate: lineMoves ? playbackRate : 0,
                        at: now()
                    )
            }
            else {
                anchor = nil
                lineMoves = true
                // A library track's cover that is still loading is not the
                // clip's picture.
                clearArtworkLoad()
            }
            shown = .preview(target)
            writtenLibrary = nil
            rate = playbackRate
            var info: [String: Any] = [:]
            info[MPMediaItemPropertyTitle] = target.name
            // A preview clip always has a known length; track it through the
            // shared path so the scrubber is enabled, as with a library track.
            trackDuration(durationMs, into: &info)
            info[MPNowPlayingInfoPropertyPlaybackRate] = playbackRate
            publish(info, on: MPNowPlayingInfoCenter.default())
        }
    }
#endif
