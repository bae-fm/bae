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
                    "CoverSheetView": [.body: 2],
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
                "AppKit attaches the cover picker. Its gallery read, refresh and arriving artwork lay out the new sheet.",
                [
                    "Artwork": [.body: 12],
                    "CoverSheetView": [.body: 3],
                    "MacButton": [.body: 4],
                    "MacCoverGallery": [.body: 3],
                    "MacCoverPreview": [.body: 3],
                    "MacCoverTile": [.body: 4],
                    "MacModalHeader": [.body: 3],
                ]
            )
        ]
    )

    static let openImageInEditorTurns = TurnException(
        interaction: .releaseEditor(.openImageInEditor),
        turns: 4,
        reason:
            "AppKit attaches the cover picker and opens its lightbox. The picture, caption and thumbnails lay out as their reads land. Repeats count from 14 to 16 turns."
    )

    static let openImageInEditorExceptions = exceptions(
        of: .releaseEditor(.openImageInEditor),
        [
            (
                "AppKit attaches the cover picker and opens its lightbox. The picture, caption and thumbnails lay out as their reads land.",
                [
                    "Artwork": [.body: 18],
                    "CoverSheetView": [.body: 3],
                    "MacButton": [.body: 5],
                    "MacCoverGallery": [.body: 4],
                    "MacCoverPreview": [.body: 4],
                    "MacCoverTile": [.body: 4],
                    "MacLightbox": [.body: 2],
                    "MacModalHeader": [.body: 4],
                    "MacThumbnailStrip": [.body: 2],
                ]
            )
        ]
    )
}
