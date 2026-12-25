import BaeKit

extension BridgeReleaseGallery {
    /// The gallery as core answers a request that focuses `focus`.
    public func shown(focus: BridgeCoverKey?) -> BridgeReleaseGallery {
        var gallery = self
        gallery.shown = bridgeFakeReleaseGalleryShown(
            gallery: self,
            focus: focus
        )
        return gallery
    }
}
