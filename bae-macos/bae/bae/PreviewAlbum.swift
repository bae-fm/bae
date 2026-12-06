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

        /// Returns this album with the release that core shows when a request
        /// chooses `chosenReleaseId`. Core shows the chosen release if the
        /// album holds it, otherwise the primary release, which a fixture
        /// lists first.
        func showing(chosenReleaseId: String?) -> PreviewAlbum {
            var album = self
            album.shownReleaseIndex =
                releases.firstIndex { $0.id == chosenReleaseId } ?? 0
            return album
        }

        /// What the head read returns.
        var head: BridgeAlbumHead {
            BridgeAlbumHead(album: album, rating: rating)
        }

        /// What the release choices read returns.
        var choices: BridgeAlbumReleaseChoices {
            BridgeAlbumReleaseChoices(
                releases: releases.map {
                    BridgeReleaseChoice(id: $0.id, name: $0.name)
                },
                shownReleaseIndex: UInt32(shownReleaseIndex),
                shownReleaseCanBecomePrimary: shownReleaseIndex > 0,
                showsReleaseChoices: releases.count > 1
            )
        }

        /// What the track list read returns.
        var trackList: BridgeAlbumTrackList {
            BridgeAlbumTrackList(
                trackGroups: trackGroups,
                revealedTrack: nil
            )
        }

        /// What the four reads return together.
        var page: AlbumPageValue {
            AlbumPageValue(
                head: head,
                choices: choices,
                release: shownRelease,
                trackList: trackList
            )
        }

        /// The page as the Mac page draws it.
        var detail: AlbumDetail {
            AlbumDetail(page: page)
        }
    }
#endif
