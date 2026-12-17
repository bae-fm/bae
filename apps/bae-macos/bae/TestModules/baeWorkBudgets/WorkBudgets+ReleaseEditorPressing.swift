import BaeKitViews

extension WorkBudgets {
    static let changeReleaseMediumCountTurns = TurnException(
        interaction: .releaseEditor(.changeReleaseMediumCount),
        turns: 5,
        reason:
            "The displayed count changes beside the stepper and the edited form enables Cancel."
    )

    static let changeReleaseMediumCountExceptions = exceptions(
        of: .releaseEditor(.changeReleaseMediumCount),
        [
            (
                "The displayed count changes beside the stepper and the edited form enables Cancel.",
                [
                    "CardHeader": [.body: 2],
                    "MacButton": [.body: 13],
                    "ReleaseEditControls": [.body: 4],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 4],
                ]
            )
        ]
    )

    static let removeReleaseMediumTurns = TurnException(
        interaction: .releaseEditor(.removeReleaseMedium),
        turns: 4,
        reason:
            "The carrier and its stepper leave the row. The Add medium control widens and offers the carrier again."
    )

    static let removeReleaseMediumExceptions = exceptions(
        of: .releaseEditor(.removeReleaseMedium),
        [
            (
                "The carrier and stepper leave the row. The wider Add medium control and its restored choice change the field layout. The enclosing form lays out at its new height.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 16],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                    "MacAlbumArtistField": [.body: 2],
                    "MacButton": [.body: 14],
                    "MacIconButton": [.body: 7],
                    "MacInlineField": [.body: 16],
                    "MacMenuOpener": [.body: 4],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "MediaCountsEditor": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let removeReleaseDiscogsDetailTurns = TurnException(
        interaction: .releaseEditor(.removeReleaseDiscogsDetail),
        turns: 3,
        reason: "The detail and its Remove button leave the pressing grid."
    )

    static let removeReleaseDiscogsDetailExceptions = exceptions(
        of: .releaseEditor(.removeReleaseDiscogsDetail),
        [
            (
                "The detail and its Remove button leave the pressing grid.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 14],
                    "DiscogsDetailsEditor": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                    "MacButton": [.body: 9],
                    "MacIconButton": [.body: 7],
                    "MacInlineField": [.body: 14],
                    "MacMenuOpener": [.body: 3],
                    "MacReleaseFields": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let addReleaseLabelTurns = TurnException(
        interaction: .releaseEditor(.addReleaseLabel),
        turns: 3,
        reason:
            "The new label row and its fields lay out under the existing labels."
    )

    static let addReleaseLabelExceptions = exceptions(
        of: .releaseEditor(.addReleaseLabel),
        [
            (
                "The new label row and its fields lay out under the existing labels.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let removeReleaseLabelTurns = TurnException(
        interaction: .releaseEditor(.removeReleaseLabel),
        turns: 3,
        reason: "Removing the label moves the fields below its row."
    )

    static let removeReleaseLabelExceptions = exceptions(
        of: .releaseEditor(.removeReleaseLabel),
        [
            (
                "Removing the label moves the fields below its row.",
                [
                    "CardHeader": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                ]
            )
        ]
    )

    static let addReleaseBarcodeTurns = TurnException(
        interaction: .releaseEditor(.addReleaseBarcode),
        turns: 3,
        reason: "The pressing grid lays out the added barcode field."
    )

    static let addReleaseBarcodeExceptions = exceptions(
        of: .releaseEditor(.addReleaseBarcode),
        [
            (
                "The pressing grid lays out the added barcode field.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let removeReleaseBarcodeTurns = TurnException(
        interaction: .releaseEditor(.removeReleaseBarcode),
        turns: 3,
        reason:
            "The barcode row leaves the grid and the Add barcode control replaces it."
    )

    static let removeReleaseBarcodeExceptions = exceptions(
        of: .releaseEditor(.removeReleaseBarcode),
        [
            (
                "The barcode row leaves the grid and the Add barcode control replaces it.",
                [
                    "CardHeader": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                ]
            )
        ]
    )

    static let setReleaseCountryTurns = TurnException(
        interaction: .releaseEditor(.setReleaseCountry),
        turns: 3,
        reason:
            "The menu closes and the header receives the form with the selected release area."
    )

    static let setReleaseCountryExceptions = exceptions(
        of: .releaseEditor(.setReleaseCountry),
        [
            (
                "The menu closes and the header receives the form with the selected release area.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let setReleasePackagingTurns = TurnException(
        interaction: .releaseEditor(.setReleasePackaging),
        turns: 3,
        reason:
            "The menu closes and the header receives the form with the selected packaging."
    )

    static let setReleasePackagingExceptions = exceptions(
        of: .releaseEditor(.setReleasePackaging),
        [
            (
                "The menu closes and the header receives the form with the selected packaging.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let addReleaseDiscogsDetailTurns = TurnException(
        interaction: .releaseEditor(.addReleaseDiscogsDetail),
        turns: 4,
        reason:
            "The menu closes and the card lays out the new detail and its Remove button."
    )

    static let addReleaseDiscogsDetailExceptions = exceptions(
        of: .releaseEditor(.addReleaseDiscogsDetail),
        [
            (
                "The menu closes and the card lays out the new detail and its Remove button.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 34],
                    "DiscogsDetailsEditor": [.body: 2],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 9],
                    "MacIconButton": [.body: 7],
                    "MacInlineField": [.body: 14],
                    "MacMenuOpener": [.body: 3],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacStepper": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let editReleaseLabelExceptions = exceptions(
        of: .releaseEditor(.editReleaseLabel),
        [
            (
                "Return replaces the form and redraws the pressing header with the edited label.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let editReleaseBarcodeExceptions = exceptions(
        of: .releaseEditor(.editReleaseBarcode),
        [
            (
                "Return replaces the form and redraws the pressing header with the edited barcode.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let editReleasePressingYearTurns = TurnException(
        interaction: .releaseEditor(.editReleasePressingYear),
        turns: 4,
        reason:
            "Return commits the field and the editor lays out the pressing fields with the changed form."
    )

    static let editReleasePressingYearExceptions = exceptions(
        of: .releaseEditor(.editReleasePressingYear),
        [
            (
                "The fields receive the replacement form after Return commits the pressing year.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 11],
                    "DiscogsDetailsEditor": [.body: 2],
                    "MacAlbumArtistField": [.body: 2],
                    "MacButton": [.body: 21],
                    "MacFormHeading": [.body: 2],
                    "MacIconButton": [.body: 6],
                    "MacInlineField": [.body: 11],
                    "MacMenuOpener": [.body: 7],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MediaCountsEditor": [.body: 2],
                    "OptionalFactPicker": [.body: 4],
                    "ReleaseAreaPicker": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let setReleaseStatusTurns = TurnException(
        interaction: .releaseEditor(.setReleaseStatus),
        turns: 3,
        reason:
            "The menu closes and the inline fields receive the form with the selected status."
    )

    static let setReleaseStatusExceptions = exceptions(
        of: .releaseEditor(.setReleaseStatus),
        [
            (
                "The menu closes and the inline fields receive the form with the selected status.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 10],
                    "MacAlbumArtistField": [.body: 2],
                    "MacInlineField": [.body: 10],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let addReleaseMediumTurns = TurnException(
        interaction: .releaseEditor(.addReleaseMedium),
        turns: 4,
        reason:
            "The menu closes and the pressing fields lay out with the added carrier and its stepper."
    )

    static let addReleaseMediumExceptions = exceptions(
        of: .releaseEditor(.addReleaseMedium),
        [
            (
                "The menu closes and the pressing fields lay out with the added carrier and its stepper.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 16],
                    "MacAlbumArtistField": [.body: 2],
                    "MacButton": [.body: 19],
                    "MacIconButton": [.body: 9],
                    "MacInlineField": [.body: 16],
                    "MacMenuOpener": [.body: 5],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 3],
                    "MediaCountsEditor": [.body: 2],
                    "MediumCountRow": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )
}
