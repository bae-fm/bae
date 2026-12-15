#if DEBUG
    import BaeKit

    /// What core answers the album page's reads for one album: the head, the
    /// choices among its releases, the release the page shows, that release's
    /// tracks and its storage.
    public struct FakeAlbumPage: Sendable {
        public let album: BridgeAlbum
        public let head: BridgeAlbumHead
        public let choices: BridgeAlbumReleaseChoices
        public let release: BridgeRelease
        public let trackList: BridgeAlbumTrackList
        public let storage: BridgeReleaseStorageBand

        public init(
            album: BridgeAlbum,
            release: BridgeRelease,
            trackGroups: [BridgeTrackGroup],
            rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
            storage: BridgeReleaseStorageBand = .fakeOnOneDevice
        ) {
            self.album = album
            self.release = release
            self.storage = storage
            head = BridgeAlbumHead(album: album, rating: rating)
            choices = BridgeAlbumReleaseChoices(
                releases: [BridgeReleaseChoice(id: release.id, name: release.name)],
                shownReleaseIndex: 0,
                shownReleaseCanBecomePrimary: false,
                showsReleaseChoices: false
            )
            trackList = BridgeAlbumTrackList(
                trackGroups: trackGroups,
                revealedItemIndex: nil
            )
        }

        /// The album's card in the library's grid, as core sends it.
        public var appearance: BridgeAlbumAppearance {
            BridgeAlbumAppearance(
                album: album,
                primaryReleaseUnplayable: false,
                displayArtistLine: album.artistLine
            )
        }
    }

    extension BridgeReleaseStorageBand {
        /// A release whose files are on this device only, with no transfer.
        public static let fakeOnOneDevice = BridgeReleaseStorageBand(
            storageState: .onOneDevice,
            storageActions: [],
            upload: nil,
            transitioning: false,
            unplayableLine: nil,
            showsTransferLines: false,
            downloadStatus: nil,
            moveToThisDevice: nil
        )
    }
#endif
