import BaeKit

extension BridgeReleaseGallery {
    /// The groups the strip draws: core's groups in its order.
    public var stripGroups: [IosGalleryGroup<BridgeCoverKey>] {
        groups.map { group in
            IosGalleryGroup(
                id: group.kind.title,
                name: group.kind.title,
                pictures: group.pictures.map { GalleryPicture($0) }
            )
        }
    }
}
