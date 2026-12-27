import BaeKit

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness

/// The catalogs' pictures of the board's release.
enum BoardCatalogs {
    /// This device has stored their lists.
    case stored
    /// This device has yet to store their lists, and core waits on them.
    case awaited
    /// This device has no list of theirs, and core waits on none.
    case unlisted
    /// The release names no catalog release.
    case unlinked
}

extension ShotScene {
    /// The catalogs' pictures of the board's release, each catalog's by what
    /// they show.
    static let coverArtTypes: [BridgeCoverImageType] = [
        .front, .back, .booklet, .booklet, .medium, .tray, .spine, .liner,
    ]
    static let discogsTypes: [BridgeCoverImageType] = [
        .front, .back, .booklet, .booklet, .booklet,
    ]

    nonisolated static let coverArtFrontUrl = catalogUrl(
        "caa",
        0,
        .front
    )
    nonisolated static let discogsFrontUrl = catalogUrl(
        "discogs",
        0,
        .front
    )

    /// The address of a catalog's picture. Its last part is what the picture
    /// shows, which names the art the board draws for it.
    nonisolated static func catalogUrl(
        _ catalog: String,
        _ position: Int,
        _ type: BridgeCoverImageType
    ) -> String {
        "https://lightbox.example/\(catalog)-\(position)/"
            + "\(String(describing: type).capitalized).jpg"
    }

    /// What core reads for the release the lightbox, Change cover and cover
    /// gallery boards draw: four image files, two embedded pictures, and,
    /// with `catalogs` stored, the pictures of the Cover Art Archive and
    /// Discogs. With `cover` `.saved`, the release's saved cover is none of
    /// those pictures, and core lists it first, in a group of its own.
    static func lightboxGallery(
        cover: BridgeCoverKey = .file(fileId: "front.jpg"),
        catalogs: BoardCatalogs = .stored,
        embedded: Bool = true
    ) -> BridgeReleaseGallery {
        let coverArt = coverArtTypes.enumerated()
            .map { position, type in
                catalogPicture(
                    url: catalogUrl("caa", position, type),
                    type: type,
                    source: .musicBrainz,
                    cover: cover
                )
            }
        let discogs = discogsTypes.enumerated()
            .map { position, type in
                catalogPicture(
                    url: catalogUrl("discogs", position, type),
                    type: type,
                    source: .discogs,
                    cover: cover
                )
            }
        let catalogGroups = [
            group(.catalog(sourceName: "Cover Art Archive"), coverArt),
            group(.catalog(sourceName: "Discogs"), discogs),
        ]
        var gallery = releaseGallery(
            groups: (cover == .saved
                ? [group(.cover, [savedCoverPicture])] : [])
                + [group(.releaseFiles, filePictures(cover: cover))]
                + (embedded ? [group(.embedded, embeddedPictures)] : [])
                + (catalogs == .stored ? catalogGroups : []),
            cover: cover,
            keepsDiscogsLine: catalogs == .stored
        )
        gallery.catalogLinked = catalogs != .unlinked
        if catalogs == .awaited {
            gallery.pending = ["Discogs"]
            gallery.waiting = true
        }
        return gallery
    }

    static func releaseGallery(
        groups: [BridgeReleasePictureGroup],
        cover: BridgeCoverKey,
        keepsDiscogsLine: Bool
    ) -> BridgeReleaseGallery {
        BridgeReleaseGallery(
            groups: groups,
            pending: [],
            catalogLinked: true,
            waiting: false,
            cover: cover,
            showsStrip: true,
            keepsDiscogsLine: keepsDiscogsLine,
            shown: nil
        )
    }

    /// A group of the board's release; the Discogs group's notice opens the
    /// release's Discogs page.
    static func group(
        _ kind: BridgeGalleryGroupKind,
        _ pictures: [BridgeReleasePicture],
        waiting: Bool = false
    ) -> BridgeReleasePictureGroup {
        BridgeReleasePictureGroup(
            kind: kind,
            count: UInt32(pictures.count),
            waiting: waiting,
            discogsPage: kind == .catalog(sourceName: "Discogs")
                ? PreviewData.record(.discogs, "1").url : nil,
            pictures: pictures
        )
    }

    static func filePictures(cover: BridgeCoverKey)
        -> [BridgeReleasePicture]
    {
        ["front.jpg", "back.jpg", "booklet.jpg", "disc.jpg"]
            .map {
                BridgeReleasePicture.releaseFile(
                    id: $0,
                    name: $0,
                    releaseId: "rel-board-0",
                    isCover: cover == .file(fileId: $0)
                )
            }
    }

    /// The release's saved cover, as core lists it when no other picture of
    /// the gallery is it.
    static var savedCoverPicture: BridgeReleasePicture {
        BridgeReleasePicture(
            key: .saved,
            image: .releaseImage(
                releaseId: "rel-board-0",
                source: .cover(
                    image: BridgeImageRef(
                        id: "rel-board-0",
                        version: "1",
                        imageType: .cover
                    )
                )
            ),
            name: .cover,
            choice: .cover
        )
    }

    /// The release's embedded pictures, each named by what it shows.
    static var embeddedPictures: [BridgeReleasePicture] {
        [(BridgeCoverImageType.front, 8), (.back, 1)]
            .map { type, fileCount in
                let name = String(describing: type).capitalized
                return BridgeReleasePicture(
                    key: .embedded(hash: name),
                    image: .releaseImage(
                        releaseId: "rel-board-0",
                        source: .embeddedPicture(pictureId: name)
                    ),
                    name: .embedded(
                        pictureType: type,
                        fileCount: UInt32(fileCount)
                    ),
                    choice: .offered(selection: .embeddedCover(hash: name))
                )
            }
    }

    static func catalogPicture(
        url: String,
        type: BridgeCoverImageType,
        source: BridgeCatalog,
        cover: BridgeCoverKey
    ) -> BridgeReleasePicture {
        let image = BridgeRemoteImageSet(url: url, downscaled: [])
        return BridgeReleasePicture(
            key: .remote(url: url),
            image: .remote(image: image),
            name: .catalog(label: .gallery(types: [type], comment: "")),
            choice: cover == .remote(url: url)
                ? .cover
                : .offered(
                    selection: PreviewData.catalogCoverSelection(
                        image,
                        source: source
                    )
                )
        )
    }
}
