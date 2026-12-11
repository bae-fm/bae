import BaeKit
import Foundation

/// The New playlist sheet's content while it is open: the name typed, who
/// sees the playlist, the picked tracks it starts with, in no order, with the
/// list they were picked in, and the error from a failed create. A new
/// playlist starts on Only me.
struct NewPlaylistSheetState: Identifiable {
    let id = UUID()
    var name = ""
    var sharing: BridgeSharing = .private
    let picked: DraggedTracks
    var error: DisplayError?
}
