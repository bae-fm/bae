import BaeKitViews

extension WorkBudgets {
    static let browseImagesTurns = TurnException(
        interaction: .picture(.browseImages),
        turns: 4,
        reason:
            "the window sizes the layer that opens with no picture, places it in the next turn, lays out the picture viewer with a spinner as core's read of the release's pictures answers, then lays out the picture once it loads"
    )

    static let browseImagesExceptions = exceptions(
        of: .picture(.browseImages),
        [
            (
                "the picture viewer opens over the window with no picture on it, then shows the picture as core's read of the release's pictures answers",
                [
                    "MacAlbumLightbox": [.body: 2]
                ]
            )
        ]
    )
}
