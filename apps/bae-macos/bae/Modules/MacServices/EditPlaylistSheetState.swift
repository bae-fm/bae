import BaeKit
import Foundation

/// The Edit playlist sheet's content while it is open: the playlist, its
/// name and who sees it as saved, which the sheet's fields start from, and
/// where its save is.
public struct EditPlaylistSheetState: Identifiable {
    public let id = UUID()
    public let playlistId: String
    public let name: String
    public let sharing: BridgeSharing
    public var write = PlaylistSheetWrite.editing(error: nil)

    public init(_ playlist: BridgePlaylistSummary) {
        playlistId = playlist.card.id
        name = playlist.card.name
        sharing = playlist.card.sharing
    }
}
