import SwiftUI

/// The cards' move to the columns of the width the side pane leaves: how
/// far every row stands above its place, so that the slot on top keeps its
/// place on screen while the scroll offset stays where it was. When the move
/// ends, the rows take their places and the offset moves by `shift` in the
/// same frame.
struct AlbumGridPaneMotion: Equatable {
    /// Tells this move from a later one that replaces it.
    let number: Int
    let shift: CGFloat
}
