import BaeKitViews

extension WorkBudgets {
    static let browseImagesTurns = TurnException(
        interaction: .browseImages,
        turns: 6,
        reason:
            "the window lays out again at each step as the pictures open over the window and the shown one loads; some runs split the steps over two turns more"
    )

    static let browseImagesExceptions = exceptions(
        of: .browseImages,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 6]
                ]
            ),
            (
                "the picture viewer opens over the window with no picture on it, then shows the picture as core's read of the release's pictures answers",
                [
                    "MacAlbumLightbox": [.body: 2]
                ]
            )
        ]
    )
}
