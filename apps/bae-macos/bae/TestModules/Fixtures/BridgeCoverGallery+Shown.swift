import BaeKit

extension BridgeCoverGallery {
    /// The gallery as core answers a request that focuses `focus`.
    func shown(focus: BridgeCoverKey?) -> BridgeCoverGallery {
        var gallery = self
        gallery.shown = bridgeFakeCoverGalleryShown(gallery: self, focus: focus)
        return gallery
    }
}
