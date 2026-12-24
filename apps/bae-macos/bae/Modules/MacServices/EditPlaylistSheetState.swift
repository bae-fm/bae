import BaeKit
import Foundation

/// The Edit playlist sheet's content while it is open: the playlist, its
/// name and who sees it as saved, which the sheet's fields start from, and
/// the error from a failed save.
public struct EditPlaylistSheetState: Identifiable {
    public let id = UUID()
    public let playlistId: String
    public let name: String
    public let sharing: BridgeSharing
    public var error: DisplayError?

    public init(_ playlist: BridgePlaylistSummary) {
        playlistId = playlist.card.id
        name = playlist.card.name
        sharing = playlist.card.sharing
    }
}
