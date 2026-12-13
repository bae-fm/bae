import BaeKit
import BaeKitViews

/// A track menu's Add to playlist submenu: the person's own playlists by
/// name, then New playlist…, which starts one holding the track or tracks. Nothing
/// shows until the playlists are read, or without a profile to make them
/// under.
struct AddToPlaylistMenu: MacMenuPart {
    let targets: BridgePlaylistAddTargets?
    let canCreate: Bool
    let onAdd: (String) -> Void
    let onNewPlaylist: () -> Void

    var entries: [MacMenuEntry] {
        guard let targets, canCreate else { return [] }
        var items: [MacMenuEntry] = targets.playlists.map { target in
            .item(
                MacMenuItem(verbatim: target.playlist.name) {
                    onAdd(target.playlist.id)
                }
            )
        }
        if targets.count > 0 {
            items.append(.divider)
        }
        items.append(.item(MacMenuItem("New playlist…") { onNewPlaylist() }))
        return [.submenu(String(localized: "Add to playlist"), items, nil)]
    }
}

/// What a track's menu needs to offer Add to playlist: the playlists the
/// person can add to, whether they can make one, and what choosing one, or New playlist…, does with the
/// tracks the menu acts on, given in no order.
public struct TrackPlaylistChoices {
    let targets: BridgePlaylistAddTargets?
    let canCreate: Bool
    let onAdd: (_ trackIds: [String], _ playlistId: String) -> Void
    let onNewPlaylist: (_ trackIds: [String]) -> Void

    public init(
        targets: BridgePlaylistAddTargets?,
        canCreate: Bool,
        onAdd: @escaping (_ trackIds: [String], _ playlistId: String) -> Void,
        onNewPlaylist: @escaping (_ trackIds: [String]) -> Void
    ) {
        self.targets = targets
        self.canCreate = canCreate
        self.onAdd = onAdd
        self.onNewPlaylist = onNewPlaylist
    }

    /// Whether the menu offers what `other`'s offers: the same playlists,
    /// and a new playlist or not.
    public func offersTheSame(as other: TrackPlaylistChoices) -> Bool {
        targets == other.targets && canCreate == other.canCreate
    }

    /// No playlists: the menu offers none.
    public static var none: TrackPlaylistChoices {
        TrackPlaylistChoices(
            targets: nil,
            canCreate: false,
            onAdd: { _, _ in },
            onNewPlaylist: { _ in }
        )
    }
}
