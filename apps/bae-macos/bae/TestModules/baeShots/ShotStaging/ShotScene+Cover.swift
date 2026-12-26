import BaeKit

@testable import ShotsHarness

extension ShotScene {
    /// The cover a scene's albums show: placeholder art named after the album.
    public static func cover(_ title: String) -> BridgeImageRef {
        BridgeImageRef(id: title, version: "1", imageType: .cover)
    }

    /// An album as the grids show it, with the cover named after it.
    public static func gridAlbum(
        _ title: String,
        _ artist: String,
        _ year: Int32?
    ) -> BridgeAlbum {
        BridgeAlbum(
            id: title,
            title: title,
            year: year,
            isCompilation: false,
            artistLine: .named(artist),
            primaryReleaseId: title,
            cover: cover(title)
        )
    }
}
