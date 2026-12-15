import BaeKit
import BaeKitStore
import Foundation

extension KeyedDetailQuery where Id == String, Value == BridgeAlbumHead {
    init(_ subscription: AlbumHeadSubscription, holding: HeldAnswers?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, holding: holding) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery
where Id == BridgeAlbumDetailRequest, Value == BridgeAlbumReleaseChoices {
    init(_ subscription: AlbumReleaseChoicesSubscription, holding: HeldAnswers?)
    {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, holding: holding) {
                KeyedDetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery
where Id == BridgeAlbumDetailRequest, Value == BridgeRelease {
    init(_ subscription: AlbumReleaseSubscription, holding: HeldAnswers?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, holding: holding) {
                KeyedDetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery
where Id == BridgeAlbumDetailRequest, Value == BridgeAlbumTrackList {
    init(_ subscription: AlbumTrackListSubscription, holding: HeldAnswers?) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, holding: holding) {
                KeyedDetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

/// The reads of the album page. Each is a live read of its own, pointed at
/// each item the page shows in place. The head is named by an album id; the
/// choices among its releases, the shown release and the shown release's
/// track list are each named by the album, the release chosen on its page and
/// the track it opens at.
public struct AlbumPageReads: Sendable {
    public let albumHead: @Sendable () -> DetailQuery<BridgeAlbumHead>
    public let albumReleaseChoices:
        @Sendable () -> KeyedDetailQuery<
            BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest
        >
    public let albumRelease:
        @Sendable () -> KeyedDetailQuery<
            BridgeRelease, BridgeAlbumDetailRequest
        >
    public let albumTrackList:
        @Sendable () -> KeyedDetailQuery<
            BridgeAlbumTrackList, BridgeAlbumDetailRequest
        >

    public init(
        albumHead: @escaping @Sendable () -> DetailQuery<BridgeAlbumHead> = {
            fatalError("Library album head is not installed")
        },
        albumReleaseChoices:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest
            > = {
                fatalError("Library album release choices are not installed")
            },
        albumRelease:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeRelease, BridgeAlbumDetailRequest
            > = {
                fatalError("Library album release is not installed")
            },
        albumTrackList:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeAlbumTrackList, BridgeAlbumDetailRequest
            > = {
                fatalError("Library album track list is not installed")
            }
    ) {
        self.albumHead = albumHead
        self.albumReleaseChoices = albumReleaseChoices
        self.albumRelease = albumRelease
        self.albumTrackList = albumTrackList
    }

    /// The reads of the album page through `handle`.
    public init(handle: any AppHandleProtocol, holding: HeldAnswers?) {
        self.init(
            albumHead: {
                DetailQuery(
                    handle.albums().subscribeAlbumHead(),
                    holding: holding
                )
            },
            albumReleaseChoices: {
                KeyedDetailQuery(
                    handle.albums().subscribeAlbumReleaseChoices(),
                    holding: holding
                )
            },
            albumRelease: {
                KeyedDetailQuery(
                    handle.albums().subscribeAlbumRelease(),
                    holding: holding
                )
            },
            albumTrackList: {
                KeyedDetailQuery(
                    handle.albums().subscribeAlbumTrackList(),
                    holding: holding
                )
            }
        )
    }
}

#if DEBUG
    extension AlbumPageReads {
        /// Answers the page's four reads from the fixture for each request.
        public static func fixed(
            _ page:
                @escaping @Sendable (BridgeAlbumDetailRequest) ->
                AlbumPageValue?
        ) -> AlbumPageReads {
            let answers = UnansweredCount()
            return AlbumPageReads(
                albumHead: {
                    .fixed(answers: answers) { albumId in
                        page(
                            BridgeAlbumDetailRequest(
                                albumId: albumId,
                                chosenReleaseId: nil,
                                trackId: nil
                            )
                        )?
                        .head
                    }
                },
                albumReleaseChoices: {
                    .fixed(answers: answers) { page($0)?.choices }
                },
                albumRelease: {
                    .fixed(answers: answers) { page($0)?.release }
                },
                albumTrackList: {
                    .fixed(answers: answers) { page($0)?.trackList }
                }
            )
        }
    }
#endif
