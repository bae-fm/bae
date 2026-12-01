import BaeKit
import Foundation

@testable import bae

extension BridgeReleaseGallery {
    /// The gallery as core answers a request that focuses `focus`: the shown
    /// picture is the focused one while the gallery has it, otherwise the
    /// release's cover, otherwise the first.
    func shown(focus: BridgeCoverKey?) -> BridgeReleaseGallery {
        let pictures = groups.flatMap(\.pictures)
        var gallery = self
        gallery.shown = BridgeGalleryShown.of(
            pictures.map(\.key),
            focus: focus,
            initial: pictures.first(where: \.isCover)?.key
        )
        return gallery
    }
}

extension BridgeCoverGallery {
    /// The gallery as core answers a request that focuses `focus`.
    func shown(focus: BridgeCoverKey?) -> BridgeCoverGallery {
        var gallery = self
        gallery.shown = BridgeGalleryShown.of(
            groups.flatMap(\.pictures).map(\.key),
            focus: focus,
            initial: nil
        )
        return gallery
    }
}

extension BridgeGalleryShown {
    /// The picture shown among `keys`, as core works it out.
    static func of(
        _ keys: [BridgeCoverKey],
        focus: BridgeCoverKey?,
        initial: BridgeCoverKey?
    ) -> BridgeGalleryShown? {
        func place(_ wanted: BridgeCoverKey?) -> Int? {
            wanted.flatMap { keys.firstIndex(of: $0) }
        }
        guard
            let index = place(focus) ?? place(initial)
                ?? (keys.isEmpty ? nil : 0)
        else { return nil }
        return BridgeGalleryShown(
            key: keys[index],
            position: UInt32(index),
            total: UInt32(keys.count),
            neighbours: keys.count < 2
                ? nil
                : BridgeGalleryNeighbours(
                    previous: keys[(index + keys.count - 1) % keys.count],
                    next: keys[(index + 1) % keys.count]
                )
        )
    }
}

extension KeyedDetailQuery
where Id == GalleryRequest<String>, Value == BridgeReleaseGallery {
    /// A read that answers every request with `gallery` shown on the request's
    /// focus.
    static func fixedGallery(_ gallery: BridgeReleaseGallery) -> Self {
        .fixed(answers: UnansweredCount()) { gallery.shown(focus: $0.focus) }
    }
}

extension KeyedDetailQuery
where Id == GalleryRequest<Data>, Value == BridgeCoverGallery {
    /// A read that answers every request with `gallery` shown on the request's
    /// focus.
    static func fixedGallery(_ gallery: BridgeCoverGallery) -> Self {
        .fixed(answers: UnansweredCount()) { gallery.shown(focus: $0.focus) }
    }
}
