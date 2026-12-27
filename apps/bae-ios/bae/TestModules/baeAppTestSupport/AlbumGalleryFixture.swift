import BaeKit
import FakeCore
import UIKit

enum AlbumGalleryFixture {
    private static let releaseId = AlbumPageFixture.album.primaryReleaseId
    static let cover = BridgeImageRef(id: releaseId, version: "sleeve", imageType: .cover)

    static let sleeve = BridgeReleasePicture(
        key: .file(fileId: "sleeve"),
        image: .releaseImage(releaseId: releaseId, source: .releaseFile(fileId: "sleeve")),
        name: .file(name: "Sleeve scan"),
        choice: .cover
    )
    static let insert = BridgeReleasePicture(
        key: .file(fileId: "insert"),
        image: .releaseImage(releaseId: releaseId, source: .releaseFile(fileId: "insert")),
        name: .file(name: "Insert scan"),
        choice: .offered(selection: .releaseImage(fileId: "insert"))
    )

    static func answer(_ request: BridgeReleaseGalleryRequest) -> BridgeReleaseGallery {
        gallery(
            [
                BridgeReleasePictureGroup(
                    kind: .releaseFiles,
                    count: 2,
                    discogsPage: nil,
                    pictures: [sleeve, insert]
                )
            ],
            keepsDiscogsLine: false,
            for: request
        )
    }

    /// The gallery whose sleeve is a saved cover from Discogs, its notice
    /// opening `page`, before the release's insert.
    static func discogsAnswer(
        page: URL
    ) -> @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery {
        { request in
            gallery(
                [
                    BridgeReleasePictureGroup(
                        kind: .cover,
                        count: 1,
                        discogsPage: page,
                        pictures: [sleeve]
                    ),
                    BridgeReleasePictureGroup(
                        kind: .releaseFiles,
                        count: 1,
                        discogsPage: nil,
                        pictures: [insert]
                    ),
                ],
                keepsDiscogsLine: true,
                for: request
            )
        }
    }

    private static func gallery(
        _ groups: [BridgeReleasePictureGroup],
        keepsDiscogsLine: Bool,
        for request: BridgeReleaseGalleryRequest
    ) -> BridgeReleaseGallery {
        precondition(request.releaseId == releaseId)
        return BridgeReleaseGallery(
            groups: groups,
            cover: sleeve.key,
            showsStrip: true,
            keepsDiscogsLine: keepsDiscogsLine,
            shown: nil
        )
        .shown(focus: request.focus)
    }

    static let levels = BridgePictureTiles(
        tileEdge: 512,
        levels: [
            BridgeTileLevel(width: 1024, height: 1024, columns: 2, rows: 2),
            BridgeTileLevel(width: 512, height: 512, columns: 1, rows: 1),
        ]
    )

    @MainActor
    static let bytes = png(width: 512, height: 512)

    /// A picture twice as wide as it is tall, which widens its thumbnail.
    @MainActor
    static let wideBytes = png(width: 1024, height: 512)

    @MainActor
    private static func png(width: Int, height: Int) -> Data {
        let bounds = CGRect(x: 0, y: 0, width: width, height: height)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        return UIGraphicsImageRenderer(bounds: bounds, format: format)
            .pngData { renderer in
                renderer.cgContext.setFillColor(UIColor.blue.cgColor)
                renderer.cgContext.fill(bounds)
            }
    }
}
