#if DEBUG
    import BaeKit
    import BaeKitStore

    /// What core answers the album page's reads for one album: the head, the
    /// choices among its releases, the release the page shows, that release's
    /// tracks, its storage and the files its Storage sheet lists.
    public struct FakeAlbumPage: Sendable {
        public let page: AlbumPageValue
        public let storage: BridgeReleaseStorageBand
        public let details: BridgeReleaseDetails?
        public let credits: [String: BridgeTrackCredits]
        public let files: [BridgeFile]

        public var album: BridgeAlbum { page.head.album }
        public var release: BridgeRelease { page.release }

        public init(
            page: AlbumPageValue,
            storage: BridgeReleaseStorageBand = .fakeOnOneDevice,
            details: BridgeReleaseDetails? = nil,
            credits: [String: BridgeTrackCredits] = [:],
            files: [BridgeFile] = []
        ) {
            self.page = page
            self.storage = storage
            self.details = details
            self.credits = credits
            self.files = files
        }

        public init(
            album: BridgeAlbum,
            release: BridgeRelease,
            trackGroups: [BridgeTrackGroup],
            storage: BridgeReleaseStorageBand = .fakeOnOneDevice
        ) {
            self.init(
                page: AlbumPageValue(
                    head: BridgeAlbumHead(
                        album: album,
                        rating: .stars(mine: nil, raters: nil)
                    ),
                    choices: BridgeAlbumReleaseChoices(
                        releases: [
                            BridgeReleaseChoice(
                                id: release.id,
                                name: release.name,
                                holdsCurrentTrack: false
                            )
                        ],
                        shownReleaseIndex: 0,
                        shownReleaseCanBecomePrimary: false,
                        showsReleaseChoices: false
                    ),
                    release: release,
                    trackList: BridgeAlbumTrackList(
                        trackGroups: trackGroups,
                        revealedItemIndex: nil,
                        revealedPlace: nil
                    )
                ),
                storage: storage
            )
        }

        /// The album's card in the library's grid, as core sends it.
        public var appearance: BridgeAlbumAppearance {
            BridgeAlbumAppearance(
                album: album,
                primaryReleaseUnplayable: !release.offersPlayback,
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
