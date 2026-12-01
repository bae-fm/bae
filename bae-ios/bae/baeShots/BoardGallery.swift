import BaeKit
import Foundation

/// The pictures the gallery boards draw, from the boards' own notation:
/// `Source:picture,picture;Other source:picture`, in the order the Change
/// cover sheet lists its sections. A picture is its name (`Front`,
/// `front.jpg`), and the design system draws it as Low Tide Hours' scan of
/// that name.
enum BoardGallery {
    /// The sample release the lightbox's board draws.
    static let sample =
        "Release files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back;Discogs:Front,Back,Booklet;Cover Art Archive:Front,Back"

    private static let files = "Release files"
    private static let embedded = "Embedded"

    /// The pictures of each source `groups` names, as `(source, pictures)`.
    static func sources(_ groups: String) -> [(name: String, pictures: [String])] {
        groups.split(separator: ";")
            .map { group in
                let parts = group.split(
                    separator: ":",
                    maxSplits: 1,
                    omittingEmptySubsequences: false
                )
                let pictures = parts[1].split(separator: ",").map(String.init)
                return (String(parts[0]), pictures)
            }
    }

    /// The ids of the pictures of the `sources` that stay downloading, which
    /// is every one but the `shown` picture, named as `Source:name`.
    static func stalled(_ groups: String, sources: Set<String>, shown: String?) -> [String] {
        let shownId = shown.map { $0.replacingOccurrences(of: ":", with: "/") }
        return Self.sources(groups)
            .filter { sources.contains($0.name) }
            .flatMap { source in source.pictures.map { id(source.name, $0) } }
            .filter { $0 != shownId }
    }

    /// The id a picture is read by: its source and its name.
    static func id(_ source: String, _ name: String) -> String {
        "\(source)/\(name)"
    }

    /// The gallery of `groups`. `cover` names the picture that is the
    /// release's cover as `Source:name`, the first by default, and a source in
    /// `unlisted` is one whose picture list this device has not stored.
    static func gallery(
        _ groups: String = sample,
        cover: String? = nil,
        unlisted: Set<String> = []
    ) -> BridgeReleaseGallery {
        let sources = sources(groups)
        let coverId =
            cover.map { $0.replacingOccurrences(of: ":", with: "/") }
            ?? sources.first(where: { !$0.pictures.isEmpty }).map { id($0.name, $0.pictures[0]) }
        func pictures(_ source: (name: String, pictures: [String])) -> [BridgeReleasePicture] {
            source.pictures.enumerated()
                .map { index, name in
                    picture(
                        source: source.name,
                        name: name,
                        position: index + 1,
                        isCover: id(source.name, name) == coverId
                    )
                }
        }
        return BridgeReleaseGallery(
            cover: nil,
            files: sources.first { $0.name == files }.map(pictures) ?? [],
            embedded: sources.first { $0.name == embedded }.map(pictures) ?? [],
            catalogs: sources.filter { $0.name != files && $0.name != embedded }
                .map { source in
                    BridgeCatalogPictures(
                        catalog: source.name == "Discogs" ? .discogs : .musicBrainz,
                        sourceName: source.name,
                        listed: !unlisted.contains(source.name),
                        pictures: pictures(source)
                    )
                }
        )
    }

    /// The picture `name` of `source`. Every picture is read through the
    /// release's image call, which serves a catalog's picture too, so that
    /// the scene's store answers each by its id.
    private static func picture(
        source: String,
        name: String,
        position: Int,
        isCover: Bool
    ) -> BridgeReleasePicture {
        let id = id(source, name)
        let release = BoardAlbum.lowTideHours.shownRelease.id
        let image: (BridgeGallerySource) -> BridgeCoverImageSource = {
            .releaseImage(releaseId: release, source: $0)
        }
        switch source {
        case files:
            return BridgeReleasePicture(
                key: .file(fileId: id),
                image: image(.releaseFile(fileId: id)),
                name: .file(name: name),
                selection: nil,
                isCover: isCover
            )
        case embedded:
            return BridgeReleasePicture(
                key: .embedded(hash: id),
                image: image(.embeddedPicture(pictureId: id)),
                name: .embedded(pictureType: type(of: name), fileCount: 8),
                selection: nil,
                isCover: isCover
            )
        default:
            return BridgeReleasePicture(
                key: .remote(url: id),
                image: image(.releaseFile(fileId: id)),
                name: .catalog(
                    label: .gallery(
                        reference: nil,
                        position: UInt32(position),
                        types: [type(of: name)],
                        comment: ""
                    )
                ),
                selection: nil,
                isCover: isCover
            )
        }
    }

    private static func type(of name: String) -> BridgeCoverImageType {
        let words = name.lowercased()
        return if words.contains("booklet") {
            .booklet
        }
        else if words.contains("liner") {
            .liner
        }
        else if words.contains("medium") || words.contains("disc") {
            .medium
        }
        else if words.contains("tray") {
            .tray
        }
        else if words.contains("spine") {
            .spine
        }
        else if words.contains("back") {
            .back
        }
        else {
            .front
        }
    }

    /// How the scene's store answers a picture's full-size copy, which the
    /// gallery asks for apart from the strip's thumbnails.
    enum FullSize {
        case loads
        /// The copy never arrives.
        case stalls
        /// Core cannot read it, with the error Details shows.
        case failsToRead
        /// The bytes are not an image the phone decodes.
        case undecodable
    }

    /// The image store of a gallery scene: each picture answers with the
    /// design system's scan of its name, but a picture in `stalling`, whose
    /// thumbnail stays a pulsing tile, and a full-size copy as `fullSize`
    /// says.
    static func store(
        stalling: Set<String> = [],
        fullSize: FullSize = .loads
    ) -> ImageStore {
        /// Copies bigger than this many pixels are the gallery's pictures;
        /// the strip's thumbnails are smaller.
        let fullSizePixels: UInt32 = 600
        return ImageStore(
            fetchLibraryImageBytes: { image, _ in try BoardArtwork.data(named: image.id) },
            fetchReleaseImageBytes: { _, source, pixels in
                let id =
                    switch source {
                    case .cover: nil as String?
                    case .releaseFile(let fileId): fileId
                    case .embeddedPicture(let pictureId): pictureId
                    }
                if let id, stalling.contains(id) {
                    try await Task.sleep(for: .seconds(3600))
                    throw CancellationError()
                }
                if pixels > fullSizePixels {
                    switch fullSize {
                    case .loads:
                        break
                    case .stalls:
                        try await Task.sleep(for: .seconds(3600))
                        throw CancellationError()
                    case .failsToRead:
                        throw BridgeError.Diagnostic(
                            category: .databaseBusy,
                            detail: "the picture's tiles could not be read"
                        )
                    case .undecodable:
                        return Data("not an image".utf8)
                    }
                }
                switch source {
                case .cover(let image):
                    return try BoardArtwork.data(named: image.id)
                case .releaseFile, .embeddedPicture:
                    let name = id.map { String($0.split(separator: "/").last ?? "") } ?? ""
                    return try BoardArtwork.scanData(named: name, of: "Low Tide Hours")
                }
            }
        )
    }
}
