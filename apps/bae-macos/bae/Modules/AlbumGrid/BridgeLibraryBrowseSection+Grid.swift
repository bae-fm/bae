import BaeKit

extension BridgeLibraryBrowseSection {
    /// The list positions of the artist's group, as the grid's rows take
    /// them.
    var gridPositions: BridgeAlbumGridGroupPositions {
        BridgeAlbumGridGroupPositions(
            firstPosition: firstPosition,
            albumCount: albumCount
        )
    }
}
