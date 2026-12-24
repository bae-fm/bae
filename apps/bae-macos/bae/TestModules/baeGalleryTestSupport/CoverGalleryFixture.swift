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

    var files: [GalleryPicture] = []
    var lightbox = LightboxImageLoad()
    var opensOnLightbox = false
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
        let remote = [Self.front, Self.booklet]
        let groups = [
            GallerySection(
                title: "Discogs",
                items: remote,
                count: remote.count
            ),
            GallerySection(
                title: "Your files",
                items: files,
                count: files.count
            ),
        ]
        .filter { !$0.items.isEmpty }
        let pictures = groups.flatMap(\.items)
        return GalleryContent(
            groups: groups,
            catalogLinked: true,
            isWaiting: false,
            showsStrip: true,
            shown:
                FocusedPicture.of(
                    pictures,
                    key: \.id,
                    focus: focused,
                    initial: nil
                )
                .map {
                    GalleryShown(
                        picture: $0.picture,
                        position: Int($0.position),
                        total: Int($0.total),
                        neighbors: $0.neighbours.map {
                            LightboxNeighbors(
                                previous: $0.previous,
                                next: $0.next
                            )
                        }
                    )
                }
        )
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
        let image = remoteImage(name)
        return GalleryPicture(
            id: .remote(url: image.url),
            image: .remote(image),
            label: name,
            countLine: nil,
            choice: isCover
                ? .cover
                : .offered(
                    selection: PreviewData.catalogCoverSelection(
                        image,
                        source: .discogs
                    )
                ),
            sourceLabel: "Discogs"
        )
    }
}
