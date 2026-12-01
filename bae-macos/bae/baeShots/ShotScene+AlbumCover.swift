import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// The album page's cover sheet (`mac.album.change-cover`), over the
    /// library window with the album open: the release's cover, two covers
    /// from Discogs and three image files of the release.
    static let albumCoverScenes: [ShotScene] = [
        ShotScene(
            id: "mac.album.change-cover",
            size: albumCoverSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumCoverStage(linked: true)
        },
        ShotScene(
            id: "mac.album.change-cover.no-linked-release",
            size: albumCoverSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumCoverStage(linked: false)
        },
    ]

    private static let albumCoverSize = CGSize(width: 1_200, height: 1_020)

    /// `mac.album.change-cover.no-linked-release` draws the release with no
    /// catalog release linked: no catalog section and no Refresh. The sheet
    /// is the one the album page presents: `CoverSheetView` in its
    /// `CoverGalleryFrame`, raised over the window as a modal.
    @MainActor
    private static func albumCoverStage(linked: Bool) -> ShotStage {
        let size = albumCoverSize
        let uiStore = UiStore()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            openAlbum: true
        )
        let gallery =
            linked
            ? boardReleaseGallery()
            : boardReleaseGallery(remotes: [], linked: false)
        let images = coverGalleryImages(of: "Low Tide Hours")
        let lightboxLoad = LightboxImageLoad()
        uiStore.presentSizedModal { host in
            CoverGalleryFrame(host: host) {
                CoverSheetView(
                    owner: .release(
                        id: "rel-board-0",
                        open: {
                            .fixedGallery(gallery)
                        }
                    ),
                    lightboxLoad: lightboxLoad,
                    onFindRelease: {},
                    refreshCovers: {},
                    onSelect: { _ in },
                    onDone: {}
                )
            }
            .environment(images)
        }
        return ShotStage(
            ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: boardPlayback(),
                images: images,
                size: size
            ),
            images: images
        ) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
        }
    }

    /// A cover the board's release has on Discogs: its place in the
    /// release's Discogs gallery and the side it shows.
    struct BoardRemoteCover {
        let position: UInt32
        let type: BridgeCoverImageType

        /// Where the board's covers are served from.
        static let imageHost = "https://images.example/"

        /// The name of the cover's tile on the board, which the board draws
        /// the cover's art from: `Discogs · 1 · Front`.
        var tileName: String {
            "Discogs · \(position) · \(String(describing: type).capitalized)"
        }

        /// The key core gives the cover's picture.
        var key: BridgeCoverKey { .remote(url: imageUrl) }

        /// The address of the cover's image, which holds the tile's name so
        /// the shot's image store serves the art the board draws.
        var imageUrl: String {
            "\(Self.imageHost)\(tileName).jpg"
        }

        /// The art the board draws for the Discogs image at `url`.
        static func artName(forUrl url: String) -> String {
            // A title that holds a slash is the whole name, not its last part.
            if url.hasPrefix(Self.imageHost), url.hasSuffix(".jpg") {
                return String(url.dropFirst(Self.imageHost.count).dropLast(4))
            }
            let name = (url as NSString).lastPathComponent
            return (name as NSString).deletingPathExtension
        }
    }

    /// What core reads for the board's release: its image files, two Discogs
    /// pictures and a saved cover that is the file `cover.jpg`. With `linked`
    /// false, core reads it as a release that names no catalog release; with
    /// `listed` false, as a release whose catalog lists this device has yet to
    /// store.
    static func boardReleaseGallery(
        remotes remoteCovers: [BoardRemoteCover] = [
            BoardRemoteCover(position: 1, type: .front),
            BoardRemoteCover(position: 2, type: .back),
        ],
        files fileNames: [String] = ["cover.jpg", "back.jpg", "disc.jpg"],
        releaseId: String = "rel-board-0",
        cover: BridgeCoverKey = .file(fileId: "cover.jpg"),
        linked: Bool = true,
        listed: Bool = true
    ) -> BridgeReleaseGallery {
        let files = fileNames.map {
            boardPicture(
                file: $0,
                releaseId: releaseId,
                isCover: cover == .file(fileId: $0)
            )
        }
        let catalog = remoteCovers.map { boardPicture($0, cover: cover) }
        func group(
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
        return BridgeReleaseGallery(
            groups: [group(.releaseFiles, files)]
                + (catalog.isEmpty
                    ? []
                    : [
                        group(
                            .catalog(sourceName: "Discogs"),
                            catalog,
                            waiting: !listed
                        )
                    ]),
            pending: catalog.isEmpty && !listed ? ["Discogs"] : [],
            catalogLinked: linked,
            waiting: !listed,
            cover: cover,
            showsStrip: files.count + catalog.count > 1 || !listed,
            shown: nil
        )
    }

    /// The picture core reads for `cover`, a Discogs picture.
    static func boardPicture(
        _ cover: BoardRemoteCover,
        cover savedCover: BridgeCoverKey?
    ) -> BridgeReleasePicture {
        let image = BridgeRemoteImageSet(
            url: cover.imageUrl,
            downscaled: []
        )
        let choice = PreviewData.catalogCoverChoice(image, source: .discogs)
        return BridgeReleasePicture(
            key: .remote(url: image.url),
            image: choice.image,
            name: .catalog(
                sourceName: "Discogs",
                label: .gallery(
                    reference: nil,
                    position: cover.position,
                    types: [cover.type],
                    comment: ""
                )
            ),
            selection: choice.selection,
            isCover: savedCover == .remote(url: image.url)
        )
    }

    /// The picture core reads for the image file `name` in the folder of the
    /// release `releaseId`; `isCover` says the release's cover is the file.
    static func boardPicture(
        file name: String,
        releaseId: String,
        isCover: Bool
    ) -> BridgeReleasePicture {
        BridgeReleasePicture(
            key: .file(fileId: name),
            image: .releaseImage(
                releaseId: releaseId,
                source: .releaseFile(fileId: name)
            ),
            name: .file(name: name),
            selection: .releaseImage(fileId: name),
            isCover: isCover
        )
    }
}
