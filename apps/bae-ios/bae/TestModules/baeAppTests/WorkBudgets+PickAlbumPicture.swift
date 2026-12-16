extension WorkBudgets {
    static let pickAlbumPictureTurns = TurnException(
        interaction: .pickAlbumPicture,
        turns: 4,
        reason: "The gallery moves to the selected page before the focused gallery read returns."
    )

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
                    "GalleryPage": [.body: 4], "GalleryPager": [.body: 2],
                    "IosGalleryStrip": [.body: 2], "IosGalleryThumbnailButton": [.body: 4],
                    "IosLightbox": [.body: 2],
                ]
            ),
        ]
    )
}
