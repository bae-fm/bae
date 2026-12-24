import BaeKit
import SwiftUI

@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness

extension ShotScene {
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
        return BridgeReleasePicture(
            key: .remote(url: image.url),
            image: .remote(image: image),
            name: .catalog(
                label: .gallery(
                    types: [cover.type],
                    comment: ""
                )
            ),
            choice: savedCover == .remote(url: image.url)
                ? .cover
                : .offered(
                    selection: PreviewData.catalogCoverSelection(
                        image,
                        source: .discogs
                    )
                )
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
            choice: isCover
                ? .cover : .offered(selection: .releaseImage(fileId: name))
        )
    }
}
