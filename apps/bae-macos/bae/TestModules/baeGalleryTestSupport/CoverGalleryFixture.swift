import BaeKit
import BaeKitServices
import FakeCore
import MacComponents
import SwiftUI

@testable import Fixtures
@testable import ImportConfirmation
@testable import MacServices

/// The pictures and image store used by the gallery and modal focus tests.
@MainActor
struct CoverGalleryFixture: View {
    static let front = remote("Front", isCover: true)
    static let booklet = remote("Booklet")
    private static let picture = BoardArtwork.gradient(
        named: "Lightbox fixture"
    )

    var files: [BridgeGalleryCover] = []
    var lightbox = LightboxImageLoad()
    var opensOnLightbox = false
    /// The page on Discogs of the catalog's covers, which their notice opens;
    /// nil where the picker shows none.
    var discogsPage: URL?
    var onSelect: (BridgeCoverSelection) -> Void = { _ in }
    var onDone: () -> Void = {}

    @State
    private var focused: BridgeCoverKey?

    var body: some View {
        MacCoverGallery(
            content: content,
            onFocus: { focused = $0 },
            lightboxLoad: lightbox,
            showsLightbox: opensOnLightbox,
            onSelect: onSelect,
            onDone: onDone
        )
    }

    static func imageStore(line: OwedAnswers) -> ImageStore {
        let handle = FakeAppHandle(line: line, pictureBytes: picture)
        return ImageStore(handle: handle, unanswered: line.unanswered)
    }

    static let localFile = BridgeFileVersion(
        path: Data("/scans/booklet.png".utf8),
        size: UInt64(picture.count),
        modifiedAtNs: 1
    )

    private var content: GalleryContent {
        GalleryContent(
            Self.coverGallery(files: files, discogsPage: discogsPage)
                .shown(focus: focused)
        )
    }

    /// The picker over the covers Front, which is saved, and Booklet, which a
    /// catalog offers, and `files`, as core reads it.
    static func coverGallery(
        files: [BridgeGalleryCover] = [],
        discogsPage: URL? = nil
    ) -> BridgeCoverGallery {
        gallery(
            remote: [
                remoteCover("Front", isCover: true, discogsPage: discogsPage),
                remoteCover("Booklet", discogsPage: discogsPage),
            ],
            files: files
        )
    }

    /// The picker over `remote`, the covers a catalog offers, and `files`,
    /// the folder's image files.
    private static func gallery(
        remote: [BridgeGalleryCover],
        files: [BridgeGalleryCover]
    ) -> BridgeCoverGallery {
        BridgeCoverGallery(
            catalogLinked: true,
            groups: [
                BridgeCoverGroup(
                    kind: .catalog(sourceName: "Discogs"),
                    count: UInt32(remote.count),
                    discogsPage: remote.first?.discogsPage,
                    pictures: remote
                ),
                BridgeCoverGroup(
                    kind: .releaseFiles,
                    count: UInt32(files.count),
                    discogsPage: nil,
                    pictures: files
                ),
            ]
            .filter { !$0.pictures.isEmpty },
            showsStrip: true,
            keepsDiscogsLine: remote.first?.discogsPage != nil,
            shown: nil
        )
    }

    /// The folder's image file `cover` as the picker draws it.
    static func filePicture(_ cover: BridgeGalleryCover) -> GalleryPicture {
        GalleryContent(gallery(remote: [], files: [cover])).groups[0].items[0]
    }

    /// The copies of the remote picture named `name`.
    static func remoteImage(_ name: String) -> BridgeRemoteImageSet {
        BridgeRemoteImageSet(
            url: "https://images.example/\(name)-original.png",
            downscaled: [
                BridgeDownscaledCopy(
                    url: "https://images.example/\(name)-thumb.png",
                    maxEdge: 150
                )
            ]
        )
    }

    static func remote(_ name: String, isCover: Bool = false) -> GalleryPicture
    {
        let cover = remoteCover(name, isCover: isCover)
        return GalleryContent(gallery(remote: [cover], files: []))
            .groups[0].items[0]
    }

    private static func remoteCover(
        _ name: String,
        isCover: Bool = false,
        discogsPage: URL? = nil
    ) -> BridgeGalleryCover {
        let image = remoteImage(name)
        return BridgeGalleryCover(
            key: .remote(url: image.url),
            image: .remote(image: image),
            label: .remote(
                sourceName: "Discogs",
                label: .gallery(types: [], comment: name)
            ),
            choice: isCover
                ? .cover
                : .offered(
                    selection: PreviewData.catalogCoverSelection(
                        image,
                        source: .discogs
                    )
                ),
            discogsPage: discogsPage
        )
    }
}
