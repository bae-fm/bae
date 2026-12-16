extension WorkBudgets {
    static let openAlbumGalleryExceptions = exceptions(
        of: .openAlbumGallery,
        [
            (
                "The gallery read replaces its loading view with the returned pictures.",
                ["DetailReadContainer": [.body: 2]]
            ),
            (
                "Each page measures its viewport and decodes a picture before replacing its placeholder.",
                ["GalleryPage": [.body: 4]]
            ),
            (
                "The strip appears with the gallery answer and the thumbnail views redraw as their images load.",
                ["IosGalleryStrip": [.body: 2], "IosGalleryThumbnailButton": [.body: 8]]
            ),
        ]
    )
}
