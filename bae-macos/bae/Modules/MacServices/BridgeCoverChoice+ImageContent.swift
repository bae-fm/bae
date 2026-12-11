import BaeKit
import BaeKitServices

extension BridgeCoverChoice {
    /// The cover's image, which every slot showing it draws at its own size.
    public var imageContent: ImageContent {
        ImageContent(bridge: image)
    }
}
