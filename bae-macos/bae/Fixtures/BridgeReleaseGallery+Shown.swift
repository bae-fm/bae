import BaeKit
import Foundation

@testable import bae

extension BridgeReleaseGallery {
    /// The gallery as core answers a request that focuses `focus`: the shown
    /// picture is the focused one while the gallery has it, otherwise the
    /// release's cover, otherwise the first.
    func shown(focus: BridgeCoverKey?) -> BridgeReleaseGallery {
        let pictures = groups.flatMap { group in
            group.pictures.map { (group.kind, $0) }
        }
        var gallery = self
        gallery.shown =
            FocusedPicture.of(
                pictures,
                key: \.1.key,
                focus: focus,
                initial: pictures.first(where: \.1.isCover)?.1.key
            )
            .map {
                BridgeReleaseShown(
                    picture: $0.picture.1,
                    group: $0.picture.0,
                    position: $0.position,
                    total: $0.total,
                    neighbours: $0.neighbours
                )
            }
        return gallery
    }
}

extension BridgeCoverGallery {
    /// The gallery as core answers a request that focuses `focus`.
    func shown(focus: BridgeCoverKey?) -> BridgeCoverGallery {
        var gallery = self
        gallery.shown =
            FocusedPicture.of(
                groups.flatMap { group in
                    group.pictures.map { (group.kind, $0) }
                },
                key: \.1.key,
                focus: focus,
                initial: nil
            )
            .map {
                BridgeCoverShown(
                    picture: $0.picture.1,
                    group: $0.picture.0,
                    position: $0.position,
                    total: $0.total,
                    neighbours: $0.neighbours
                )
            }
        return gallery
    }
}

/// The picture shown among pictures, as core works it out.
struct FocusedPicture<Picture> {
    let picture: Picture
    let position: UInt32
    let total: UInt32
    let neighbours: BridgeGalleryNeighbours?

    static func of(
        _ pictures: [Picture],
        key: (Picture) -> BridgeCoverKey,
        focus: BridgeCoverKey?,
        initial: BridgeCoverKey?
    ) -> FocusedPicture? {
        let keys = pictures.map(key)
        func place(_ wanted: BridgeCoverKey?) -> Int? {
            wanted.flatMap { keys.firstIndex(of: $0) }
        }
        guard
            let index = place(focus) ?? place(initial)
                ?? (keys.isEmpty ? nil : 0)
        else { return nil }
        return FocusedPicture(
            picture: pictures[index],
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
