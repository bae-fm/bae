#if DEBUG
    import BaeKit
    import Foundation

    /// A shot album as its page's four reads return it together: the album,
    /// its releases, each release's tracks by side, and the release the page
    /// shows.
    struct PreviewAlbum {
        var album: BridgeAlbum
        /// The album's releases in album order, the primary release first.
        var releases: [BridgeRelease]
        /// Each release's tracks by side, in the order of `releases`.
        var releaseTrackGroups: [[BridgeTrackGroup]]
        // periphery:ignore - read by the fixtures' head read, outside the app.
        var rating: BridgeAlbumRating
        /// The place in `releases` of the release the page shows.
        var shownReleaseIndex = 0

        init(
            album: BridgeAlbum,
            releases: [BridgeRelease],
            releaseTrackGroups: [[BridgeTrackGroup]],
            rating: BridgeAlbumRating
        ) {
            self.album = album
            self.releases = releases
            self.releaseTrackGroups = releaseTrackGroups
            self.rating = rating
        }

        /// The release the page shows.
        var shownRelease: BridgeRelease {
            get { releases[shownReleaseIndex] }
            set { releases[shownReleaseIndex] = newValue }
        }

        /// The shown release's tracks by side.
        var trackGroups: [BridgeTrackGroup] {
            get { releaseTrackGroups[shownReleaseIndex] }
            set { releaseTrackGroups[shownReleaseIndex] = newValue }
        }

        /// The shown release's tracks in playing order.
        var tracks: [BridgeTrack] {
            trackGroups.flatMap(\.tracks)
        }
    }
#endif
