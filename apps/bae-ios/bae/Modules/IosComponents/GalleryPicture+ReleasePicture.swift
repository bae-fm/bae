import BaeKit
import BaeKitServices

extension GalleryPicture<BridgeCoverKey> {
    public init(_ picture: BridgeReleasePicture) {
        self.init(
            key: picture.key,
            name: picture.name.text(),
            content: ImageContent(bridge: picture.image)
        )
    }
}
