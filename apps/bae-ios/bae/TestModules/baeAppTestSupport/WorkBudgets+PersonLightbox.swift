extension WorkBudgets {
    static let openPersonLightboxExceptions = exceptions(
        of: .personLightbox(.open),
        [
            (
                "The lightbox opens on its spinner, which the pictures replace as core's read answers.",
                ["IosPersonLightbox": [.body: 2]]
            ),
            (
                "Each page runs as it is made, and the pages on screen again as they measure their side and decode their picture.",
                ["GalleryPage": [.body: 5]]
            ),
            (
                "Each of the three thumbnails runs as it is made, as its placeholder pulses and as its picture decodes.",
                ["IosThumbnailButton": [.body: 9]]
            ),
        ]
    )

    static let pickPersonLightboxThumbnailExceptions = exceptions(
        of: .personLightbox(.pickThumbnail),
        [
            (
                "Each page follows the selection, and the picked page measures its side, starts its load and shows its picture.",
                ["GalleryPage": [.body: 7]]
            )
        ]
    )
}
