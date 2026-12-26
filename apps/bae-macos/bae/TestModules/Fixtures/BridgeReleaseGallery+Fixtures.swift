import BaeKit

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
    /// The pictures core reads for a release whose catalogs add none:
    /// `pictures`, one group of `kind`, or no group when there is none.
    static func oneGroup(
        _ kind: BridgeGalleryGroupKind,
        _ pictures: [BridgeReleasePicture]
    ) -> BridgeReleaseGallery {
        BridgeReleaseGallery(
            groups: pictures.isEmpty
                ? []
                : [
                    BridgeReleasePictureGroup(
                        kind: kind,
                        count: UInt32(pictures.count),
                        waiting: false,
                        pictures: pictures
                    )
                ],
            pending: [],
            catalogLinked: true,
            waiting: false,
            cover: pictures.first { $0.choice == .cover }?.key,
            showsStrip: pictures.count > 1,
            shown: nil
        )
    }
}
