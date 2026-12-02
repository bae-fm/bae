import BaeKit

/// One picture of a release's gallery, worded and ready for the pager and
/// the strip to draw.
struct GalleryPicture: Identifiable {
    let key: BridgeCoverKey
    /// The picture's name, as the caption and VoiceOver say it.
    let name: String
    let content: ImageContent

    var id: BridgeCoverKey { key }

    init(_ picture: BridgeReleasePicture) {
        key = picture.key
        name = picture.name.text()
        content = ImageContent(bridge: picture.image)
    }
}

extension BridgeReleaseGallery {
    /// The groups the strip draws: core's groups in its order, then each
    /// catalog still to answer, which shows its name and a spinner.
    var stripGroups: [IosGalleryGroup] {
        groups.map { group in
            IosGalleryGroup(
                id: group.kind.title,
                name: group.kind.title,
                waiting: group.waiting,
                pictures: group.pictures.map { GalleryPicture($0) }
            )
        }
            + pending.map {
                IosGalleryGroup(id: $0, name: $0, waiting: true, pictures: [])
            }
    }
}
