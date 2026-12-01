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
