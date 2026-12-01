import BaeKit
import Foundation

/// One picture of a gallery: what the Change cover sheet's tiles, its
/// preview and the lightbox draw, with the text that names it. The group it
/// is in names its source, so the name says only what the picture shows.
struct GalleryPicture: LightboxImage {
    /// Identifies the picture among the gallery's pictures.
    let id: BridgeCoverKey
    let image: ImageContent
    /// What the picture shows.
    let label: String
    /// The line under the name of an embedded picture: how many audio files
    /// hold it. Other pictures have none.
    let countLine: String?
    /// What saving the picture as the cover selects; none for the saved cover
    /// itself.
    let selection: BridgeCoverSelection?
    /// Whether this picture is the release's saved cover.
    let isCover: Bool
    /// The name of the group the picture is in, which the preview says it
    /// comes from.
    let sourceLabel: String

    static func == (lhs: GalleryPicture, rhs: GalleryPicture) -> Bool {
        lhs.id == rhs.id && lhs.isCover == rhs.isCover
            && lhs.label == rhs.label && lhs.sourceLabel == rhs.sourceLabel
    }
}

/// What a gallery draws, as core's read returns it: each source's pictures in
/// the order the sheet, the strip and the arrows walk them, and the picture
/// shown with its place.
struct GalleryContent: Equatable {
    /// A group is `waiting` while this device has no stored list of the
    /// catalog's pictures: it holds at most the saved cover.
    var groups: [LightboxGroup<GalleryPicture>]
    /// Whether a catalog links the release or candidate.
    var catalogLinked: Bool
    var shown: BridgeGalleryShown?

    static let empty = GalleryContent(
        groups: [],
        catalogLinked: true,
        shown: nil
    )

    /// Every picture, in the order the groups list them.
    var pictures: [GalleryPicture] { groups.flatMap(\.items) }

    /// Whether a catalog's list is still to arrive.
    var isWaiting: Bool { groups.contains(where: \.waiting) }

    /// The picture core says the gallery shows.
    var shownPicture: GalleryPicture? {
        guard let shown else { return nil }
        return pictures.first { $0.id == shown.key }
    }

    /// The pictures before and after the shown one.
    var neighbors: LightboxNeighbors<BridgeCoverKey>? {
        shown?.neighbours
            .map {
                LightboxNeighbors(previous: $0.previous, next: $0.next)
            }
    }

    /// Where the lightbox stands, or nothing while the gallery shows none.
    var place: LightboxPlace<GalleryPicture>? {
        shownPicture.map {
            LightboxPlace(groups: groups, current: $0, neighbors: neighbors)
        }
    }
}

/// The words for a gallery group's kind: the sheet's section heading.
private func groupTitle(_ kind: BridgeGalleryGroupKind) -> String {
    switch kind {
    case .cover: String(localized: "Cover")
    case .releaseFiles: String(localized: "Release files")
    case .embedded: String(localized: "Embedded")
    case .catalog(let sourceName): sourceName
    }
}

/// The name of an embedded picture, and the line that says how many audio
/// files hold it.
private func embeddedWords(
    _ pictureType: BridgeCoverImageType,
    fileCount: UInt32
) -> (label: String, countLine: String) {
    (
        localizedCoreString(bridgeCoverImageTypeKey(imageType: pictureType)),
        localizedCoreString("core.cover.embedded.files", Int(fileCount))
    )
}

extension GalleryContent {
    /// A library release's gallery as core read it.
    init(_ gallery: BridgeReleaseGallery) {
        self.init(
            groups: gallery.groups.map { group in
                let title = groupTitle(group.kind)
                // The saved cover that no listed picture matches comes from
                // the library's own copy.
                let source: String =
                    if case .cover = group.kind {
                        String(localized: "Library")
                    }
                    else { title }
                return LightboxGroup(
                    title: title,
                    items: group.pictures.map { Self.picture($0, in: source) },
                    waiting: group.waiting
                )
            },
            catalogLinked: gallery.catalogLinked,
            shown: gallery.shown
        )
    }

    private static func picture(
        _ picture: BridgeReleasePicture,
        in source: String
    ) -> GalleryPicture {
        var countLine: String?
        let label: String
        switch picture.name {
        case .cover: label = String(localized: "Picture")
        case .file(let name): label = name
        case .embedded(let pictureType, let fileCount):
            (label, countLine) = embeddedWords(
                pictureType,
                fileCount: fileCount
            )
        case .catalog(let name): label = coverPictureName(label: name)
        }
        return GalleryPicture(
            id: picture.key,
            image: ImageContent(bridge: picture.image),
            label: label,
            countLine: countLine,
            selection: picture.selection,
            isCover: picture.isCover,
            sourceLabel: source
        )
    }

    /// An import candidate's gallery as core read it: a group for each
    /// catalog, then the folder's images and the embedded pictures.
    init(_ gallery: BridgeCoverGallery) {
        self.init(
            groups: gallery.groups.map { group in
                let title = groupTitle(group.kind)
                return LightboxGroup(
                    title: title,
                    items: group.pictures.map { Self.picture($0, in: title) }
                )
            },
            catalogLinked: gallery.fetch != .unlinked,
            shown: gallery.shown
        )
    }

    private static func picture(
        _ cover: BridgeGalleryCover,
        in source: String
    ) -> GalleryPicture {
        var countLine: String?
        let label: String
        let selection: BridgeCoverSelection
        switch cover.label {
        case .file(let name, let chosen):
            label = name
            selection = chosen
        case .embedded(let pictureType, let fileCount, let chosen):
            (label, countLine) = embeddedWords(
                pictureType,
                fileCount: fileCount
            )
            selection = chosen
        case .remote(_, let name, let chosen):
            label = coverPictureName(label: name)
            selection = chosen
        }
        return GalleryPicture(
            id: cover.key,
            image: ImageContent(bridge: cover.image),
            label: label,
            countLine: countLine,
            selection: selection,
            isCover: false,
            sourceLabel: source
        )
    }
}

extension BridgeCoverChoice {
    /// The cover's image, which every slot showing it draws at its own size.
    var imageContent: ImageContent {
        ImageContent(bridge: image)
    }
}
