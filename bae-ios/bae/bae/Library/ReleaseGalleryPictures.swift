import BaeKit

/// One picture of a release's gallery, worded and ready for the pager and
/// the strip to draw.
struct GalleryPicture: Identifiable {
    let key: BridgeCoverKey
    /// The picture's name, as the caption and VoiceOver say it.
    let name: String
    let content: ImageContent

    var id: BridgeCoverKey { key }

    init(_ picture: BridgeReleasePicture, in kind: BridgeGalleryGroupKind) {
        key = picture.key
        name = picture.name.text(in: kind)
        content = ImageContent(bridge: picture.image)
    }
}

/// One group core gives, worded: the pictures it lists under its name, and
/// the spinner of a source whose list has not arrived.
struct IosGalleryGroup: Identifiable {
    let id: String
    let name: String
    let waiting: Bool
    let pictures: [GalleryPicture]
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
                pictures: group.pictures.map { GalleryPicture($0, in: group.kind) }
            )
        }
            + pending.map {
                IosGalleryGroup(id: $0, name: $0, waiting: true, pictures: [])
            }
    }
}
