import BaeKit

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
