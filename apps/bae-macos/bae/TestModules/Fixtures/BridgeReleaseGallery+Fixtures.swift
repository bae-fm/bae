import BaeKit
import Foundation

extension BridgeReleasePicture {
    /// The picture core reads for the image file `fileId`, named `name`, in the
    /// folder of the release `releaseId`; `isCover` says the release's cover is
    /// the file.
    static func releaseFile(
        id fileId: String,
        name: String,
        releaseId: String,
        isCover: Bool
    ) -> BridgeReleasePicture {
        BridgeReleasePicture(
            key: .file(fileId: fileId),
            image: .releaseImage(
                releaseId: releaseId,
                source: .releaseFile(fileId: fileId)
            ),
            name: .file(name: name),
            choice: isCover
                ? .cover : .offered(selection: .releaseImage(fileId: fileId))
        )
    }
}

extension BridgeReleaseGallery {
    /// The pictures core reads for a release with one group: `pictures`, of
    /// `kind`, or no group when there is none. `discogsPage` is the page the
    /// group's Discogs data notice opens.
    static func oneGroup(
        _ kind: BridgeGalleryGroupKind,
        _ pictures: [BridgeReleasePicture],
        discogsPage: URL? = nil
    ) -> BridgeReleaseGallery {
        BridgeReleaseGallery(
            groups: pictures.isEmpty
                ? []
                : [
                    BridgeReleasePictureGroup(
                        kind: kind,
                        count: UInt32(pictures.count),
                        waiting: false,
                        discogsPage: discogsPage,
                        pictures: pictures
                    )
                ],
            pending: [],
            catalogLinked: true,
            waiting: false,
            cover: pictures.first { $0.choice == .cover }?.key,
            showsStrip: pictures.count > 1,
            keepsDiscogsLine: discogsPage != nil,
            shown: nil
        )
    }
}
