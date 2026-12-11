import BaeKit

@testable import bae

extension ShotScene {
    /// The cover a scene's albums show: placeholder art named after the album.
    public static func cover(_ title: String) -> BridgeImageRef {
        BridgeImageRef(id: title, version: "1", imageType: .cover)
    }
}
