import BaeKit

/// One picture of a release's gallery, as the pager and the strip draw it.
struct GalleryPicture: Identifiable {
    /// Names the picture among the gallery's: its source and its key.
    let id: String
    /// The picture's name, as the caption and VoiceOver say it.
    let name: String
    let content: ImageContent
    let isCover: Bool
}

/// The pictures core's grouped read of a release gives, in the order it
/// gives them: the saved cover when no picture is it, the image files, the
/// embedded pictures, then each catalog. The groups are core's: this words
/// them and lists their pictures for the pager.
struct ReleaseGalleryPictures {
    let groups: [IosGalleryGroup]
    let pictures: [GalleryPicture]

    /// The gallery of `gallery`, or nil when it has no picture.
    init?(_ gallery: BridgeReleaseGallery) {
        var groups: [IosGalleryGroup] = []
        var pictures: [GalleryPicture] = []
        func add(
            _ id: String,
            _ name: String,
            listed: Bool = true,
            _ source: [BridgeReleasePicture]
        ) {
            guard !source.isEmpty || !listed else { return }
            let entries = source.map { picture in
                GalleryPicture(
                    id: "\(id) \(Self.key(picture.key))",
                    name: picture.name.text(sourceName: name),
                    content: ImageContent(bridge: picture.image),
                    isCover: picture.isCover
                )
            }
            pictures += entries
            groups.append(
                IosGalleryGroup(
                    id: id,
                    name: name,
                    listed: listed,
                    thumbnails: entries.map {
                        IosGalleryThumbnail(id: $0.id, name: $0.name, content: $0.content)
                    }
                )
            )
        }
        add("cover", localizedCoreString("core.gallery.cover"), gallery.cover.map { [$0] } ?? [])
        add("files", String(localized: "Release files"), gallery.files)
        add("embedded", String(localized: "Embedded"), gallery.embedded)
        for catalog in gallery.catalogs {
            add(
                "catalog \(catalog.sourceName)",
                catalog.sourceName,
                listed: catalog.listed,
                catalog.pictures
            )
        }
        guard !pictures.isEmpty else { return nil }
        self.groups = groups
        self.pictures = pictures
    }

    /// The release's cover among the pictures, if one is.
    var cover: GalleryPicture? { pictures.first(where: \.isCover) }

    func picture(_ id: String) -> GalleryPicture? {
        pictures.first { $0.id == id }
    }

    /// Whether there is more than one thing to choose from: a lone picture
    /// has no strip, and a source with no stored list counts for the spinner
    /// it shows.
    var showsStrip: Bool {
        pictures.count + groups.filter { !$0.listed }.count > 1
    }

    private static func key(_ key: BridgeCoverKey) -> String {
        switch key {
        case .saved: "saved"
        case .remote(let url): url
        case .file(let fileId): fileId
        case .embedded(let hash): hash
        }
    }
}
