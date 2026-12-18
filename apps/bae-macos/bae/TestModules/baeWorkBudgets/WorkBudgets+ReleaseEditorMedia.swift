import BaeKitViews

extension WorkBudgets {
    static let closeEditorCoverPickerExceptions = exceptions(
        of: .releaseEditor(.closeEditorCoverPicker),
        [
            (
                "The editor's fields update when the cover picker detaches and focus returns.",
                [
                    "CommittedTextField": [.body: 40],
                    "MacAlbumPicker": [.body: 4],
                    "MacPopUpButton": [.body: 4],
                    "MacStepper": [.body: 4],
                ]
            )
        ]
    )

    static let closeEditorDocumentTurns = TurnException(
        interaction: .releaseEditor(.closeEditorDocument),
        turns: 3,
        reason:
            "The document panel closes and the editor's controls update as focus returns."
    )

    static let closeEditorDocumentExceptions = exceptions(
        of: .releaseEditor(.closeEditorDocument),
        [
            (
                "The document panel closes and the editor's controls update as focus returns.",
                [
                    "CommittedTextField": [.body: 30],
                    "MacAlbumPicker": [.body: 3],
                    "MacPopUpButton": [.body: 3],
                    "MacStepper": [.body: 3],
                    "ModalHosted": [.body: 6],
                ]
            )
        ]
    )

    static let changeCoverInEditorTurns = TurnException(
        interaction: .releaseEditor(.changeCoverInEditor),
        turns: 8,
        reason:
            "The cover picker shows the write in progress, closes, and the editor receives and loads the new cover."
    )

    static let changeCoverInEditorExceptions = exceptions(
        of: .releaseEditor(.changeCoverInEditor),
        [
            (
                "The cover picker shows the write in progress and closes. The editor's fields redraw as focus returns and the new cover version loads.",
                [
                    "Artwork": [.body: 11],
                    "CommittedTextField": [.body: 40],
                    "CoverSheetView": [.body: 2],
                    "MacAlbumPicker": [.body: 4],
                    "MacButton": [.body: 12],
                    "MacCoverGallery": [.body: 2],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 4],
                    "MacModalHeader": [.body: 2],
                    "MacPopUpButton": [.body: 4],
                    "MacStepper": [.body: 4],
                    "PrimaryButtonStyle.Face": [.body: 6],
                ]
            )
        ]
    )

    static let advanceEditorLightboxTurns = TurnException(
        interaction: .releaseEditor(.advanceEditorLightbox),
        turns: 6,
        reason:
            "The next picture, its caption and the selected thumbnail update as the gallery read and image arrive, in some runs in a turn more."
    )

    static let closeEditorLightboxTurns = TurnException(
        interaction: .releaseEditor(.closeEditorLightbox),
        turns: 3,
        reason:
            "The lightbox closes and the cover picker lays out again, which AppKit splits over two or three turns with the same questions."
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

    static let readEditorDocumentTurns = TurnException(
        interaction: .releaseEditor(.readEditorDocument),
        turns: 3,
        reason:
            "The document's panel appears over the release editor after the file read answers."
    )

    static let readEditorDocumentExceptions = exceptions(
        of: .releaseEditor(.readEditorDocument),
        [
            (
                "The editor's fields redraw as the document panel takes the keyboard focus.",
                [
                    "CommittedTextField": [.body: 20],
                    "MacAlbumPicker": [.body: 2],
                    "MacPopUpButton": [.body: 2],
                    "MacStepper": [.body: 2],
                ]
            )
        ]
    )

    static let openEditorCoverPickerTurns = TurnException(
        interaction: .releaseEditor(.openEditorCoverPicker),
        turns: 11,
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
                    "CommittedTextField": [.body: 40],
                    "CoverSheetView": [.body: 3],
                    "MacAlbumPicker": [.body: 4],
                    "MacButton": [.body: 4],
                    "MacCoverGallery": [.body: 3],
                    "MacCoverPreview": [.body: 3],
                    "MacCoverSectionHeading": [.body: 1],
                    "MacCoverTile": [.body: 4],
                    "MacHairline": [.body: 2],
                    "MacModalHeader": [.body: 3],
                    "MacPopUpButton": [.body: 4],
                    "MacStepper": [.body: 4],
                    "PrimaryButtonStyle.Face": [.body: 1],
                ]
            )
        ]
    )

    static let openImageInEditorTurns = TurnException(
        interaction: .releaseEditor(.openImageInEditor),
        turns: 15,
        reason:
            "AppKit attaches the cover picker and opens its lightbox. The picture, caption and thumbnails lay out as their reads land."
    )

    static let openImageInEditorExceptions = exceptions(
        of: .releaseEditor(.openImageInEditor),
        [
            (
                "AppKit attaches the cover picker and opens its lightbox. The picture, caption and thumbnails lay out as their reads land.",
                [
                    "Artwork": [.body: 18],
                    "CommittedTextField": [.body: 40],
                    "CoverSheetView": [.body: 3],
                    "MacAlbumPicker": [.body: 4],
                    "MacButton": [.body: 5],
                    "MacCoverGallery": [.body: 4],
                    "MacCoverPreview": [.body: 4],
                    "MacCoverTile": [.body: 4],
                    "MacLightbox": [.body: 2],
                    "MacModalHeader": [.body: 4],
                    "MacPopUpButton": [.body: 4],
                    "MacStepper": [.body: 4],
                    "MacThumbnailStrip": [.body: 2],
                ]
            )
        ]
    )
}
