import BaeKit
import Foundation

/// The New playlist sheet's content while it is open: the name typed, who
/// sees the playlist, the picked tracks it starts with, in no order, with the
/// list they were picked in, and the error from a failed create. A new
/// playlist starts on Only me.
public struct NewPlaylistSheetState: Identifiable {
    public let id = UUID()
    public var name = ""
    public var sharing: BridgeSharing = .private
    public let picked: DraggedTracks
    public var error: DisplayError?

    public init(
        name: String = "",
        sharing: BridgeSharing = .private,
        picked: DraggedTracks,
        error: DisplayError? = nil
    ) {
        self.name = name
        self.sharing = sharing
        self.picked = picked
        self.error = error
    }
}
