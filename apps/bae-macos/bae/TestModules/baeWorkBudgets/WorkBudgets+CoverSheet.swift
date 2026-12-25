import BaeKitViews

extension WorkBudgets {
    static let coverSheetExceptions: [[Exception]] =
        [
            .coverSheet(.pressTwoTiles),
            .coverSheet(.browseWithArrow),
            .coverSheet(.goRoundWithArrow),
        ]
        .map { interaction in
            exceptions(
                of: interaction,
                [
                    (
                        "the preview and the two tiles whose ring moves draw their pictures again as the preview shows another",
                        ["Artwork": [.body: 6]]
                    )
                ]
            )
        }
        + [
            exceptions(
                of: .coverSheet(.scrollPictures),
                [
                    (
                        "the three tiles that come near the view start their loads, then take their pictures' shapes",
                        ["Artwork": [.body: 6]]
                    )
                ]
            ),
            exceptions(
                of: .coverSheet(.saveWithReturn),
                [
                    (
                        "the sheet shows the save in progress, then that it ended, before it goes",
                        [
                            "MacAlbumChangeCover": [.body: 2],
                            "MacButton": [.body: 2],
                            "MacCoverGallery": [.body: 2],
                            "MacCoverPreview": [.body: 2],
                            "MacCoverTile": [.body: 6],
                            "MacModalHeader": [.body: 2],
                        ]
                    )
                ]
            ),
        ]
}
