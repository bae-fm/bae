import Foundation

extension WorkBudgets {
    static let pickAlbumPictureExceptions = exceptions(
        of: .pickAlbumPicture,
        [
            (
                "Moving the gallery read from one picture to the next updates the detail container.",
                ["DetailReadContainer": [.body: 2]]
            ),
            (
                "The selection moves immediately, then the focused read updates the pager, the caption, and the strip.",
                [
                    "GalleryPager": [.body: 2], "IosThumbnailStrip": [.body: 2],
                    "IosThumbnailButton": [.body: 4], "IosLightbox": [.body: 2],
                ]
            ),
            (
                "Both pages follow the selection and the read. A phone also lays the picked page out, which then loads its picture. A Mac did both as the gallery opened.",
                ["GalleryPage": [.body: ProcessInfo.processInfo.isiOSAppOnMac ? 4 : 6]]
            ),
        ]
    )
}
