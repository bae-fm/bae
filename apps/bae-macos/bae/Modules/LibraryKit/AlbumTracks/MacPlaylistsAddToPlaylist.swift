import BaeKit
import BaeKitViews

/// A track menu's Add to playlist submenu: the person's own playlists by
/// name, then New playlist…, which starts one holding the track or tracks. Nothing
/// shows until the playlists are read, or without a profile to make them
/// under. After a read that failed before it answered, the submenu says so, with
/// Details…, which shows why.
struct MacPlaylistsAddToPlaylist: MacMenuPart {
    let offer: TrackPlaylistChoices.Offer
    let onAdd: (String) -> Void
    let onNewPlaylist: () -> Void
    let onShowDetails: (DisplayError) -> Void

    var entries: [MacMenuEntry] {
        let items: [MacMenuEntry]
        switch offer {
        case .notOffered: return []
        case .unread(let error):
            items = [
                .note(String(localized: "Could not read your library")),
                .item(MacMenuItem("Details…") { onShowDetails(error) }),
            ]
        case .offered(let targets, let targetsEmpty):
            items = playlists(targets, targetsEmpty: targetsEmpty)
        }
        return [.submenu(String(localized: "Add to playlist"), items, nil)]
    }

    /// Each playlist of `targets`, then New playlist….
    private func playlists(
        _ targets: [BridgePlaylistCard],
        targetsEmpty: Bool
    ) -> [MacMenuEntry] {
        var items: [MacMenuEntry] = targets.map { target in
            .item(
                MacMenuItem(verbatim: target.name) {
                    onAdd(target.id)
                }
            )
        }
        if !targetsEmpty {
            items.append(.divider)
        }
        items.append(.item(MacMenuItem("New playlist…") { onNewPlaylist() }))
        return items
    }
}

/// What a track's menu needs to offer Add to playlist: what it can offer, and
/// what choosing a playlist, or New playlist…, does with the tracks the menu
/// acts on, given in no order.
public struct TrackPlaylistChoices {
    /// What a track's menu can offer of Add to playlist, as the library's
    /// reads last answered.
    public enum Offer: Equatable, Sendable {
        /// Nothing: the person can't make playlists, or the reads haven't
        /// answered.
        case notOffered
        /// A read failed before it answered, with this error.
        case unread(DisplayError)
        /// The person's own playlists, and whether they have none.
        case offered([BridgePlaylistCard], targetsEmpty: Bool)
    }

    let offer: Offer
    let onAdd: (_ trackIds: [String], _ playlistId: String) -> Void
    let onNewPlaylist: (_ trackIds: [String]) -> Void
    /// Shows why the reads failed.
    let onShowDetails: (DisplayError) -> Void

    public init(
        offer: Offer,
        onAdd: @escaping (_ trackIds: [String], _ playlistId: String) -> Void,
        onNewPlaylist: @escaping (_ trackIds: [String]) -> Void,
        onShowDetails: @escaping (DisplayError) -> Void
    ) {
        self.offer = offer
        self.onAdd = onAdd
        self.onNewPlaylist = onNewPlaylist
        self.onShowDetails = onShowDetails
    }

    /// Whether the menu offers what `other`'s offers.
    public func offersTheSame(as other: TrackPlaylistChoices) -> Bool {
        offer == other.offer
    }

    /// No playlists: the menu offers none.
    public static var none: TrackPlaylistChoices {
        TrackPlaylistChoices(
            offer: .notOffered,
            onAdd: { _, _ in },
            onNewPlaylist: { _ in },
            onShowDetails: { _ in }
        )
    }
}
