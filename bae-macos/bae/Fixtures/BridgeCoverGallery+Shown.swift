import BaeKit
import Foundation

@testable import bae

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
