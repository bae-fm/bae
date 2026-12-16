import BaeKit
import UIKit

enum AlbumGalleryFixture {
    private static let releaseId = AlbumPageFixture.album.primaryReleaseId
    static let cover = BridgeImageRef(id: releaseId, version: "sleeve", imageType: .cover)

    static let sleeve = BridgeReleasePicture(
        key: .file(fileId: "sleeve"),
        image: .releaseImage(releaseId: releaseId, source: .releaseFile(fileId: "sleeve")),
        name: .file(name: "Sleeve scan"),
        selection: nil,
        isCover: true
    )
    private static let insert = BridgeReleasePicture(
        key: .file(fileId: "insert"),
        image: .releaseImage(releaseId: releaseId, source: .releaseFile(fileId: "insert")),
        name: .file(name: "Insert scan"),
        selection: nil,
        isCover: false
    )

    static func answer(_ request: BridgeReleaseGalleryRequest) -> BridgeReleaseGallery {
        precondition(request.releaseId == releaseId)
        let showsInsert = request.focus == insert.key
        let shown = showsInsert ? insert : sleeve
        let other = showsInsert ? sleeve : insert
        return BridgeReleaseGallery(
            groups: [
                BridgeReleasePictureGroup(
                    kind: .releaseFiles,
                    count: 2,
                    pictures: [sleeve, insert]
                )
            ],
            cover: sleeve.key,
            showsStrip: true,
            shown: BridgeReleaseShown(
                picture: shown,
                group: .releaseFiles,
                position: showsInsert ? 1 : 0,
                total: 2,
                neighbours: BridgeGalleryNeighbours(previous: other.key, next: other.key)
            )
        )
    }

    static let levels = BridgePictureTiles(
        tileEdge: 512,
        levels: [
            BridgeTileLevel(width: 1024, height: 1024, columns: 2, rows: 2),
            BridgeTileLevel(width: 512, height: 512, columns: 1, rows: 1),
        ]
    )

    @MainActor
    static func bytes() -> Data {
        let bounds = CGRect(x: 0, y: 0, width: 512, height: 512)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        return UIGraphicsImageRenderer(bounds: bounds, format: format)
            .pngData { renderer in
                renderer.cgContext.setFillColor(UIColor.blue.cgColor)
                renderer.cgContext.fill(bounds)
            }
    }
}
