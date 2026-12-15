import BaeKit
import BaeKitServices
import Foundation

/// One picture of a gallery: what the Change cover sheet's tiles, its
/// preview and the lightbox draw, with the text that names it. The group it
/// is in names its source, so the name says only what the picture shows.
public struct GalleryPicture: LightboxImage, Sendable {
    /// Identifies the picture among the gallery's pictures.
    public let id: BridgeCoverKey
    public let image: ImageContent
    /// What the picture shows.
    public let label: String
    /// The line under the name of an embedded picture: how many audio files
    /// hold it. Other pictures have none.
    public let countLine: String?
    /// What saving the picture as the cover selects; none for the saved cover
    /// itself.
    public let selection: BridgeCoverSelection?
    /// Whether this picture is the release's saved cover.
    public let isCover: Bool
    /// The name of the group the picture is in, which the preview says it
    /// comes from.
    public let sourceLabel: String

    public static func == (lhs: GalleryPicture, rhs: GalleryPicture) -> Bool {
        lhs.id == rhs.id && lhs.isCover == rhs.isCover
            && lhs.label == rhs.label && lhs.sourceLabel == rhs.sourceLabel
    }
}

/// The picture a gallery shows, with its place among all its pictures
/// counted from zero, how many there are, and the pictures around it, as
/// core's read returns them.
public struct GalleryShown: Equatable {
    public let picture: GalleryPicture
    public let position: Int
    public let total: Int
    public let neighbors: LightboxNeighbors<BridgeCoverKey>?
}

/// One section of the Change cover sheet: the pictures of one source under its
/// name, with the count core's read gave it. A section `waits` while this
/// device has no stored list of the catalog's pictures: it holds at most the
/// saved cover.
public struct GallerySection: Equatable, Identifiable {
    public let title: String
    public let items: [GalleryPicture]
    public let count: Int
    var waiting = false

    public var id: String { title }
}

/// What a gallery draws, as core's read returns it: each source's pictures in
/// the order the sheet, the strip and the arrows walk them, and the picture
/// shown with its place.
public struct GalleryContent: Equatable {
    public var groups: [GallerySection]
    /// The catalogs whose list is still to arrive and that have no picture,
    /// which only the lightbox's strip names, each with a spinner.
    var pending: [String] = []
    /// Whether a catalog links the release or candidate.
    public var catalogLinked: Bool
    /// Whether a catalog's list of pictures is still to arrive.
    public var isWaiting: Bool
    /// Whether the lightbox shows its strip.
    var showsStrip: Bool
    public var shown: GalleryShown?

    static var empty: GalleryContent {
        GalleryContent(
            groups: [],
            catalogLinked: true,
            isWaiting: false,
            showsStrip: false,
            shown: nil
        )
    }

    /// Where the lightbox stands, or nothing while the gallery shows none.
    public var place: LightboxPlace<GalleryPicture>? {
        shown.map {
            LightboxPlace(
                groups: groups.map {
                    LightboxGroup(
                        title: $0.title,
                        items: $0.items,
                        waiting: $0.waiting
                    )
                }
                    + pending.map {
                        LightboxGroup(title: $0, items: [], waiting: true)
                    },
                current: $0.picture,
                neighbors: $0.neighbors,
                showsStrip: showsStrip
            )
        }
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

/// The words for the source a picture comes from, which the preview says: the
/// saved cover that no listed picture matches comes from the library's own
/// copy.
private func sourceLabel(_ kind: BridgeGalleryGroupKind) -> String {
    if case .cover = kind { return String(localized: "Library") }
    return kind.title
}

private func neighbors(
    _ around: BridgeGalleryNeighbours?
) -> LightboxNeighbors<BridgeCoverKey>? {
    around.map { LightboxNeighbors(previous: $0.previous, next: $0.next) }
}

extension GalleryContent {
    /// A library release's gallery as core read it.
    init(_ gallery: BridgeReleaseGallery) {
        self.init(
            groups: gallery.groups.map { group in
                GallerySection(
                    title: group.kind.title,
                    items: group.pictures.map {
                        Self.picture($0, in: sourceLabel(group.kind))
                    },
                    count: Int(group.count),
                    waiting: group.waiting
                )
            },
            pending: gallery.pending,
            catalogLinked: gallery.catalogLinked,
            isWaiting: gallery.waiting,
            showsStrip: gallery.showsStrip,
            shown: gallery.shown.map { shown in
                GalleryShown(
                    picture: Self.picture(
                        shown.picture,
                        in: sourceLabel(shown.group)
                    ),
                    position: Int(shown.position),
                    total: Int(shown.total),
                    neighbors: neighbors(shown.neighbours)
                )
            }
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
        case .catalog(let name): label = CoverPictureName.text(for: name)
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
                let title = group.kind.title
                return GallerySection(
                    title: title,
                    items: group.pictures.map { Self.picture($0, in: title) },
                    count: Int(group.count)
                )
            },
            catalogLinked: gallery.fetch != .unlinked,
            isWaiting: false,
            showsStrip: gallery.showsStrip,
            shown: gallery.shown.map { shown in
                GalleryShown(
                    picture: Self.picture(
                        shown.picture,
                        in: sourceLabel(shown.group)
                    ),
                    position: Int(shown.position),
                    total: Int(shown.total),
                    neighbors: neighbors(shown.neighbours)
                )
            }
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
            label = CoverPictureName.text(for: name)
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
