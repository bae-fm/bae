import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation

extension KeyedDetailQuery
where Id == GalleryRequest<String>, Value == BridgeReleaseGallery {
    /// A read that answers every request with `gallery` shown on the request's
    /// focus.
    public static func fixedGallery(_ gallery: BridgeReleaseGallery) -> Self {
        .fixed(answers: UnansweredCount()) { gallery.shown(focus: $0.focus) }
    }
}

extension KeyedDetailQuery
where Id == GalleryRequest<Data>, Value == BridgeCoverGallery {
    /// A read that answers every request with `gallery` shown on the request's
    /// focus.
    public static func fixedGallery(_ gallery: BridgeCoverGallery) -> Self {
        .fixed(answers: UnansweredCount()) { gallery.shown(focus: $0.focus) }
    }
}
