#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore

    /// The track the test's playback values name, and what playback does
    /// with it: the fact that core's track-list reads join onto their rows.
    struct FakeCurrentTrack: Equatable, Sendable {
        let trackId: String
        let state: BridgeCurrentTrackState

        /// The track `values` name, or none while playback is stopped.
        init?(_ values: BridgePlaybackValues) {
            guard let trackId = values.state.trackId,
                let state = values.state.currentTrackState
            else { return nil }
            self.trackId = trackId
            self.state = state
        }
    }

    extension FakeCurrentTrack? {
        /// The mark of `trackId`'s row: playback's state for the current
        /// track, none for every other row.
        func mark(of trackId: String) -> BridgeCurrentTrackState? {
            self?.trackId == trackId ? self?.state : nil
        }

        /// Whether the change from `self` to `other` changes the mark of
        /// any of `trackIds`' rows.
        func changesAnyMark(
            to other: FakeCurrentTrack?,
            of trackIds: some Sequence<String>
        ) -> Bool {
            trackIds.contains { mark(of: $0) != other.mark(of: $0) }
        }
    }

    extension FakeAlbumPages {
        /// Mark the row of the track `values` name in each album track list,
        /// as core's read does when playback names it.
        func playbackChanged(_ values: BridgePlaybackValues) {
            let (old, new) = currentTrack.swap(to: FakeCurrentTrack(values))
            guard old != new else { return }
            for read in trackReads.all { read.currentTrackChanged() }
        }
    }

    extension FakePeople {
        /// Mark the row of the track `values` name in each work's tracks, as
        /// core's read does when playback names it.
        func playbackChanged(_ values: BridgePlaybackValues) {
            let (old, new) = currentTrack.swap(to: FakeCurrentTrack(values))
            guard old != new else { return }
            for read in workTrackReads.all {
                read.currentTrackChanged(from: old, to: new)
            }
        }
    }

    extension Recorded where Value == FakeCurrentTrack? {
        /// Records `new` as the current track and gives the one it replaces
        /// with it.
        fileprivate func swap(
            to new: FakeCurrentTrack?
        ) -> (old: FakeCurrentTrack?, new: FakeCurrentTrack?) {
            let old = change { current in
                defer { current = new }
                return current
            }
            return (old, new)
        }
    }

    extension BridgeAlbumTrackList {
        /// The list with each row marked as core's read marks it while
        /// `current` is the current track.
        func marked(_ current: FakeCurrentTrack?) -> BridgeAlbumTrackList {
            var list = self
            list.trackGroups = trackGroups.map { group in
                var group = group
                group.tracks = group.tracks.map { track in
                    var track = track
                    track.current = current.mark(of: track.id)
                    return track
                }
                return group
            }
            return list
        }
    }
#endif
