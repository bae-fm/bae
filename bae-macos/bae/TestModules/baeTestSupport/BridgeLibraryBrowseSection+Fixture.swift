import BaeKit

extension BridgeLibraryBrowseSection {
    /// An artist's group of `albumCount` albums from `firstPosition`, whose
    /// cards show an artist line as `artistLines` says, each by default, with
    /// no picture and the album count line core delivers.
    public static func fixture(
        _ id: String,
        title: String,
        firstPosition: UInt64,
        albumCount: UInt64,
        artistLines: [Bool]? = nil
    ) -> BridgeLibraryBrowseSection {
        BridgeLibraryBrowseSection(
            id: id,
            title: title,
            image: nil,
            firstPosition: firstPosition,
            albumCount: albumCount,
            artistLines: artistLines
                ?? Array(repeating: true, count: Int(albumCount))
        )
    }
}
