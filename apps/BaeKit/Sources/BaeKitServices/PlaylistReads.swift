import BaeKit
import BaeKitStore
import Foundation

/// The two live reads of a playlist's page, as the page's `PageDeletes` names
/// them.
public enum PlaylistPageRead: Hashable {
    case head, entries
}

extension KeyedDetailQuery where Id == String, Value == BridgePlaylistHead {
    init(_ subscription: PlaylistHeadSubscription, unanswered: UnansweredCount?)
    {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

extension KeyedDetailQuery
where Id == String, Value == [BridgePlaylistEntryRow] {
    init(
        _ subscription: PlaylistEntriesSubscription,
        unanswered: UnansweredCount?
    ) {
        self.init(
            setId: { try subscription.setId(id: $0) },
            values: PulledValues(subscription, unanswered: unanswered) {
                DetailDelivery(id: $0.id, value: $0.value)
            }
        )
    }
}

/// The reads of the playlist screens: every playlist this device holds, the
/// targets of Add to playlist, whether each of the two lists is empty, whether
/// the person can make a playlist, and a playlist page's head and entries. Each is a live read of its own.
public struct PlaylistReads: Sendable {
    /// Open the live read of every playlist this device holds.
    public let playlists: @Sendable () -> PulledValues<[BridgePlaylistListRow]>
    /// Open the live read of the person's own playlists, the targets of Add
    /// to playlist.
    public let playlistAddTargets:
        @Sendable () -> PulledValues<[BridgePlaylistCard]>
    /// Open the live read of whether this device holds no playlist, or none of
    /// the person's own.
    public let playlistsEmpty: @Sendable (_ own: Bool) -> PulledValues<Bool>
    /// Open the live read of whether the person can make a playlist.
    public let canCreatePlaylist: @Sendable () -> PulledValues<Bool>
    /// Open the playlist page head's live read, pointed at each playlist it
    /// shows in place.
    public let playlistHead: @Sendable () -> DetailQuery<BridgePlaylistHead>
    /// Open the playlist page entries' live read, pointed at each playlist it
    /// shows in place.
    public let playlistEntries:
        @Sendable () -> DetailQuery<[BridgePlaylistEntryRow]>

    public init(
        playlists:
            @escaping @Sendable () -> PulledValues<[BridgePlaylistListRow]> = {
                fatalError("Library playlists are not installed")
            },
        playlistAddTargets:
            @escaping @Sendable () -> PulledValues<[BridgePlaylistCard]> =
            {
                fatalError("Library playlist add targets are not installed")
            },
        playlistsEmpty:
            @escaping @Sendable (Bool) -> PulledValues<Bool> = { _ in
                fatalError("Library playlists-empty is not installed")
            },
        canCreatePlaylist:
            @escaping @Sendable () -> PulledValues<Bool> = {
                fatalError("Library can-create-playlist is not installed")
            },
        playlistHead:
            @escaping @Sendable () -> DetailQuery<BridgePlaylistHead> = {
                fatalError("Library playlist head is not installed")
            },
        playlistEntries:
            @escaping @Sendable () -> DetailQuery<[BridgePlaylistEntryRow]> = {
                fatalError("Library playlist entries are not installed")
            }
    ) {
        self.playlists = playlists
        self.playlistAddTargets = playlistAddTargets
        self.playlistsEmpty = playlistsEmpty
        self.canCreatePlaylist = canCreatePlaylist
        self.playlistHead = playlistHead
        self.playlistEntries = playlistEntries
    }

    /// The reads of the playlist screens through `handle`.
    public init(handle: any AppHandleProtocol, unanswered: UnansweredCount?) {
        self.init(
            playlists: {
                PulledValues(
                    handle.playlists().subscribePlaylists(),
                    unanswered: unanswered
                )
            },
            playlistAddTargets: {
                PulledValues(
                    handle.playlists().subscribePlaylistAddTargets(),
                    unanswered: unanswered
                )
            },
            playlistsEmpty: {
                PulledValues(
                    handle.playlists().subscribePlaylistsEmpty(own: $0),
                    unanswered: unanswered
                )
            },
            canCreatePlaylist: {
                PulledValues(
                    handle.playlists().subscribeCanCreatePlaylist(),
                    unanswered: unanswered
                ) {
                    $0.canCreate
                }
            },
            playlistHead: {
                DetailQuery(
                    handle.playlists().subscribePlaylistHead(),
                    unanswered: unanswered
                )
            },
            playlistEntries: {
                DetailQuery(
                    handle.playlists().subscribePlaylistEntries(),
                    unanswered: unanswered
                )
            }
        )
    }
}
