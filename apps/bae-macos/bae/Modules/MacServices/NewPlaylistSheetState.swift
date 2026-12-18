import BaeKit
import Foundation

/// The New playlist sheet's content while it is open: the picked tracks the
/// playlist starts with, in no order, with the list they were picked in, and
/// the error from a failed create. The sheet holds the name typed and who
/// sees the playlist.
public struct NewPlaylistSheetState: Identifiable {
    public let id = UUID()
    public let picked: DraggedTracks
    public var error: DisplayError?

    public init(picked: DraggedTracks, error: DisplayError? = nil) {
        self.picked = picked
        self.error = error
    }
}
