import BaeKitViews

extension WorkBudgets {
    static let closeEditorDocumentExceptions = exceptions(
        of: .releaseEditor(.closeEditorDocument),
        [
            (
                "The document panel closes and the editor's controls update as focus returns.",
                [
                    "ModalHosted": [.body: 6]
                ]
            )
        ]
    )

    static let closeCoverPickerWhileSavingTurns = TurnException(
        interaction: .releaseEditor(.closeCoverPickerWhileSaving),
        turns: 3,
        reason:
            "The cover picker shows the write in progress, its sheets close, and the alert with the failure opens."
    )

    static let closeCoverPickerWhileSavingExceptions = exceptions(
        of: .releaseEditor(.closeCoverPickerWhileSaving),
        [
            (
                "The cover picker shows the write in progress, and its sheets close.",
                [
                    "MacAlbumChangeCover": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacCoverGallery": [.body: 2],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 4],
                    "MacModalHeader": [.body: 2],
                ]
            )
        ]
    )

    static let changeCoverInEditorTurns = TurnException(
        interaction: .releaseEditor(.changeCoverInEditor),
        turns: 4,
        reason:
            "The cover picker shows the write in progress, closes, and the editor receives and loads the new cover."
    )

    static let changeCoverInEditorExceptions = exceptions(
        of: .releaseEditor(.changeCoverInEditor),
        [
            (
                "The cover picker shows the write in progress and closes, and the new cover version loads.",
                [
                    "Artwork": [.body: 11],
                    "MacAlbumChangeCover": [.body: 2],
                    "MacButton": [.body: 12],
                    "MacCoverGallery": [.body: 2],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 4],
                    "MacModalHeader": [.body: 2],
                ]
            )
        ]
    )

    static let advanceEditorLightboxExceptions = exceptions(
        of: .releaseEditor(.advanceEditorLightbox),
        [
            (
                "Artwork updates the preview and the two thumbnails when the selected image changes.",
                ["Artwork": [.body: 10]]
            )
        ]
    )

    static let openEditorCoverPickerTurns = TurnException(
        interaction: .releaseEditor(.openEditorCoverPicker),
        turns: 3,
        reason:
            "AppKit attaches the cover picker. Its gallery read, refresh and arriving artwork lay out the new sheet."
    )

    static let openEditorCoverPickerExceptions = exceptions(
        of: .releaseEditor(.openEditorCoverPicker),
        [
            (
                "AppKit attaches the cover picker. Its gallery read, refresh and arriving artwork lay out the new sheet, and each of its two tiles takes its picture as it comes near the view.",
                [
                    "Artwork": [.body: 10],
                    "ArtworkPicture": [.body: 10],
                    "MacAlbumChangeCover": [.body: 3],
                    "MacButton": [.body: 4],
                    "MacCoverGallery": [.body: 3],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 6],
                    "MacModalHeader": [.body: 3],
                ]
            )
        ]
    )

    static let openImageInEditorTurns = TurnException(
        interaction: .releaseEditor(.openImageInEditor),
        turns: 5,
        reason:
            "AppKit attaches the cover picker and opens its lightbox, which asks for the picture at the size its stage took. The picture, caption and thumbnails lay out as their reads land."
    )

    static let openImageInEditorExceptions = exceptions(
        of: .releaseEditor(.openImageInEditor),
        [
            (
                "AppKit attaches the cover picker and opens its lightbox. The picture, caption and thumbnails lay out as their reads land. Each of the picker's two tiles takes its picture as it comes near the view.",
                [
                    "Artwork": [.body: 14],
                    "ArtworkPicture": [.body: 14],
                    "MacAlbumChangeCover": [.body: 3],
                    "MacButton": [.body: 4],
                    "MacCoverGallery": [.body: 3],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 6],
                    "MacLightbox": [.body: 2],
                    "MacLightboxStageImage": [.body: 5],
                    "MacModalHeader": [.body: 3],
                    "MacThumbnailStrip": [.body: 2],
                ]
            )
        ]
    )
}
