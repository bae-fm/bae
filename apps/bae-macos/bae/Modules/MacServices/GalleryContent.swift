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
    /// Whether this picture is the saved cover of the release or folder, or
    /// is offered as it.
    public let choice: BridgeCoverChoice
    /// Whether this picture is the saved cover of the release or folder.
    public var isCover: Bool { choice == .cover }
    /// What saving the picture as the cover selects; none for the picture the
    /// saved cover is.
    public var selection: BridgeCoverSelection? {
        switch choice {
        case .cover: nil
        case .offered(let selection): selection
        }
    }
    /// The name of the group the picture is in, which the preview says it
    /// comes from.
    public let sourceLabel: String

    public static func == (lhs: GalleryPicture, rhs: GalleryPicture) -> Bool {
        lhs.id == rhs.id && lhs.choice == rhs.choice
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
    /// The page on Discogs that the notice beside the picture opens; nil shows
    /// no notice.
    public let discogsPage: URL?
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
    /// The page on Discogs that the notice after the section's pictures opens;
    /// nil shows no notice.
    public let discogsPage: URL?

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
    /// Whether the lightbox keeps the line for Discogs' data notice.
    var keepsDiscogsLine: Bool
    public var shown: GalleryShown?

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
                showsStrip: showsStrip,
                discogsLine: keepsDiscogsLine
                    ? LightboxDiscogsLine(page: $0.discogsPage) : nil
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
                    waiting: group.waiting,
                    discogsPage: group.discogsPage
                )
            },
            pending: gallery.pending,
            catalogLinked: gallery.catalogLinked,
            isWaiting: gallery.waiting,
            showsStrip: gallery.showsStrip,
            keepsDiscogsLine: gallery.keepsDiscogsLine,
            shown: gallery.shown.map { shown in
                GalleryShown(
                    picture: Self.picture(
                        shown.picture,
                        in: sourceLabel(shown.group)
                    ),
                    position: Int(shown.position),
                    total: Int(shown.total),
                    neighbors: neighbors(shown.neighbours),
                    discogsPage: shown.discogsPage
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
            choice: picture.choice,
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
                    count: Int(group.count),
                    discogsPage: group.discogsPage
                )
            },
            catalogLinked: gallery.fetch != .unlinked,
            isWaiting: false,
            showsStrip: gallery.showsStrip,
            keepsDiscogsLine: gallery.keepsDiscogsLine,
            shown: gallery.shown.map { shown in
                GalleryShown(
                    picture: Self.picture(
                        shown.picture,
                        in: sourceLabel(shown.group)
                    ),
                    position: Int(shown.position),
                    total: Int(shown.total),
                    neighbors: neighbors(shown.neighbours),
                    discogsPage: shown.picture.discogsPage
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
        switch cover.label {
        case .file(let name):
            label = name
        case .embedded(let pictureType, let fileCount):
            (label, countLine) = embeddedWords(
                pictureType,
                fileCount: fileCount
            )
        case .remote(_, let name):
            label = CoverPictureName.text(for: name)
        }
        return GalleryPicture(
            id: cover.key,
            image: ImageContent(bridge: cover.image),
            label: label,
            countLine: countLine,
            choice: cover.choice,
            sourceLabel: source
        )
    }
}
