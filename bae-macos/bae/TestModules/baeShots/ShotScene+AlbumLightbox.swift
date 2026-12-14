import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// The album page's lightbox over every picture of the release, which the
    /// cover in the expanded album panel opens, over the library window with
    /// the album open: at rest on the cover (`mac.album.lightbox`), when the
    /// picture does not load (`.failed`) or its zoom does not (`.zoom-failed`),
    /// while the catalogs' pictures download (`.catalogs-loading`), and while
    /// this device has no stored list of them (`.no-stored-list`).
    static let albumLightboxScenes: [ShotScene] = [
        ShotScene(
            id: "mac.album.lightbox",
            size: albumLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumLightboxStage(
                lightboxGallery(),
                opensOn: nil,
                picture: .shown
            )
        },
        ShotScene(
            id: "mac.album.lightbox.failed",
            size: albumLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumLightboxStage(
                lightboxGallery(),
                opensOn: .remote(url: discogsFrontUrl),
                picture: .noBytes
            )
        },
        ShotScene(
            id: "mac.album.lightbox.zoom-failed",
            size: albumLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumLightboxStage(
                lightboxGallery(),
                opensOn: nil,
                picture: .unreadable
            )
        },
        ShotScene(
            id: "mac.album.lightbox.catalogs-loading",
            size: albumLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumLightboxStage(
                lightboxGallery(cover: .remote(url: coverArtFrontUrl)),
                opensOn: .remote(url: coverArtFrontUrl),
                picture: .catalogsDownloading
            )
        },
        ShotScene(
            id: "mac.album.lightbox.no-stored-list",
            size: albumLightboxSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumLightboxStage(
                noStoredListGallery,
                opensOn: nil,
                picture: .shown
            )
        },
    ]

    private static let albumLightboxSize = CGSize(width: 1_200, height: 1_020)

    /// How the lightbox's pictures read.
    private enum LightboxPicture {
        /// Core reads every picture.
        case shown
        /// The catalog serves no image, so the failure has no Details.
        case noBytes
        /// Core's read of the release's cover fails, with its error behind
        /// Details.
        case unreadable
        /// The catalogs' pictures other than the shown one never arrive, so
        /// their thumbnails stay grey.
        case catalogsDownloading
    }

    /// The widest the strip asks for a picture, in pixels; the lightbox asks
    /// for more.
    nonisolated private static let galleryPixels: UInt32 = 1_600

    /// The catalogs' pictures of the board's release, each catalog's by what
    /// they show.
    private static let coverArtTypes: [BridgeCoverImageType] = [
        .front, .back, .booklet, .booklet, .medium, .tray, .spine, .liner,
    ]
    private static let discogsTypes: [BridgeCoverImageType] = [
        .front, .back, .booklet, .booklet, .booklet,
    ]

    nonisolated private static let coverArtFrontUrl = catalogUrl(
        "caa",
        0,
        .front
    )
    nonisolated private static let discogsFrontUrl = catalogUrl(
        "discogs",
        0,
        .front
    )

    /// The address of a catalog's picture. Its last part is what the picture
    /// shows, which names the art the board draws for it.
    nonisolated private static func catalogUrl(
        _ catalog: String,
        _ position: Int,
        _ type: BridgeCoverImageType
    ) -> String {
        "https://lightbox.example/\(catalog)-\(position)/"
            + "\(String(describing: type).capitalized).jpg"
    }

    /// What core reads for the release the lightbox boards draw: four image
    /// files, two embedded pictures, and the pictures of the Cover Art Archive
    /// and Discogs.
    private static func lightboxGallery(
        cover: BridgeCoverKey = .file(fileId: "front.jpg")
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
        return releaseGallery(
            groups: [
                group(.releaseFiles, filePictures(cover: cover)),
                group(.embedded, embeddedPictures),
                group(.catalog(sourceName: "Cover Art Archive"), coverArt),
                group(.catalog(sourceName: "Discogs"), discogs),
            ],
            cover: cover
        )
    }

    /// The release with no stored list of its catalogs' pictures: its cover is
    /// a Cover Art Archive picture, which that catalog's group shows first,
    /// and Discogs has shown none yet.
    private static var noStoredListGallery: BridgeReleaseGallery {
        let cover = BridgeCoverKey.remote(url: coverArtFrontUrl)
        let coverPicture = catalogPicture(
            url: coverArtFrontUrl,
            type: .front,
            source: .musicBrainz,
            cover: cover
        )
        var gallery = releaseGallery(
            groups: [
                group(.releaseFiles, filePictures(cover: cover)),
                group(.embedded, embeddedPictures),
                group(
                    .catalog(sourceName: "Cover Art Archive"),
                    [coverPicture],
                    waiting: true
                ),
            ],
            cover: cover
        )
        gallery.pending = ["Discogs"]
        gallery.waiting = true
        return gallery
    }

    private static func releaseGallery(
        groups: [BridgeReleasePictureGroup],
        cover: BridgeCoverKey
    ) -> BridgeReleaseGallery {
        BridgeReleaseGallery(
            groups: groups,
            pending: [],
            catalogLinked: true,
            waiting: false,
            cover: cover,
            showsStrip: true,
            shown: nil
        )
    }

    private static func group(
        _ kind: BridgeGalleryGroupKind,
        _ pictures: [BridgeReleasePicture],
        waiting: Bool = false
    ) -> BridgeReleasePictureGroup {
        BridgeReleasePictureGroup(
            kind: kind,
            count: UInt32(pictures.count),
            waiting: waiting,
            pictures: pictures
        )
    }

    private static func filePictures(cover: BridgeCoverKey)
        -> [BridgeReleasePicture]
    {
        ["front.jpg", "back.jpg", "booklet.jpg", "disc.jpg"]
            .map {
                boardPicture(
                    file: $0,
                    releaseId: "rel-board-0",
                    isCover: cover == .file(fileId: $0)
                )
            }
    }

    /// The release's embedded pictures, each named by what it shows.
    private static var embeddedPictures: [BridgeReleasePicture] {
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
                    selection: .embeddedCover(hash: name),
                    isCover: false
                )
            }
    }

    private static func catalogPicture(
        url: String,
        type: BridgeCoverImageType,
        source: BridgeCatalog,
        cover: BridgeCoverKey
    ) -> BridgeReleasePicture {
        let choice = PreviewData.catalogCoverChoice(
            BridgeRemoteImageSet(url: url, downscaled: []),
            source: source
        )
        return BridgeReleasePicture(
            key: .remote(url: url),
            image: choice.image,
            name: .catalog(label: .gallery(types: [type], comment: "")),
            selection: choice.selection,
            isCover: cover == .remote(url: url)
        )
    }

    @MainActor
    private static func albumLightboxStage(
        _ gallery: BridgeReleaseGallery,
        opensOn picture: BridgeCoverKey?,
        picture state: LightboxPicture
    ) -> ShotStage {
        let uiStore = UiStore()
        // The open album's detail draws under the lightbox's scrim once its
        // read answers, which nothing else the scene waits for brings.
        let detailAnswered = AlbumDetailAnswered()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            openAlbum: true,
            detailAnswered: detailAnswered
        )
        let images = lightboxCoverImages(state)
        // Every catalog picture's thumbnail but the shown one.
        let downloading =
            gallery.groups.flatMap(\.pictures)
            .count {
                if case .remote = $0.key {
                    true
                }
                else {
                    false
                }
            } - 1
        let load = LightboxImageLoad()
        let galleryState = CoverGalleryState(
            owner: .release(
                id: "rel-board-0",
                open: { .fixedGallery(gallery) }
            ),
            focus: picture,
            onFailure: { uiStore.showError($0) },
            refresh: {}
        )
        uiStore.presentLightbox(.release(galleryState))
        galleryState.start()
        return ShotStage(
            ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: boardPlayback(),
                images: images,
                size: albumLightboxSize,
                window: AnyView(MacMainWindowContainer(lightboxLoad: load))
            ),
            isReady: {
                guard (backing.session.albums.list?.positionCount ?? 0) > 0,
                    detailAnswered.answered
                else { return false }
                switch state {
                case .shown:
                    return load.phase.image != nil
                        && images.unansweredImages == 0
                case .noBytes, .unreadable:
                    if case .failed = load.phase {
                        return images.unansweredImages == 0
                    }
                    return false
                case .catalogsDownloading:
                    return load.phase.image != nil
                        && images.unansweredImages == downloading
                }
            }
        )
    }

    /// The pictures of the lightbox and its strip, which read as `picture`
    /// says.
    private static func lightboxCoverImages(_ picture: LightboxPicture)
        -> ImageStore
    {
        ImageStore(
            fetchLibraryImageBytes: { image, _ in
                try BoardArtwork.data(named: image.id)
            },
            fetchReleaseImageBytes: { _, source, pixels in
                switch source {
                case .cover:
                    if case .unreadable = picture, pixels > galleryPixels {
                        throw BridgeError.Diagnostic(
                            category: .network,
                            detail: "dns error"
                        )
                    }
                    return try BoardArtwork.data(named: "Low Tide Hours")
                case .releaseFile(let id), .embeddedPicture(let id):
                    if case .unreadable = picture, id == "front.jpg",
                        pixels > galleryPixels
                    {
                        throw BridgeError.Diagnostic(
                            category: .network,
                            detail: "dns error"
                        )
                    }
                    return try BoardArtwork.scanData(
                        named: id,
                        of: "Low Tide Hours"
                    )
                }
            },
            fetchRemoteImage: { image, pixels in
                if case .noBytes = picture, pixels > galleryPixels {
                    return nil
                }
                if case .catalogsDownloading = picture,
                    image.url != coverArtFrontUrl
                {
                    try await Task.neverAnswers()
                }
                return try BoardArtwork.scanData(
                    named: BoardRemoteCover.artName(forUrl: image.url),
                    of: "Low Tide Hours"
                )
            }
        )
    }
}
