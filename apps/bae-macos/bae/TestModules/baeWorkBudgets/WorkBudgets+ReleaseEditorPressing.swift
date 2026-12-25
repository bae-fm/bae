import BaeKitViews

extension WorkBudgets {
    static let changeReleaseMediumCountExceptions = exceptions(
        of: .releaseEditor(.changeReleaseMediumCount),
        [
            (
                "The displayed count changes beside the stepper and the edited form enables Cancel.",
                [
                    "CardHeader": [.body: 2],
                    "MacButton": [.body: 13],
                    "ReleaseEditControls": [.body: 4],
                    "SaveRowControls": [.body: 4],
                ]
            )
        ]
    )

    static let removeReleaseMediumExceptions = exceptions(
        of: .releaseEditor(.removeReleaseMedium),
        [
            (
                "The carrier and stepper leave the row. The wider Add medium control and its restored choice change the field layout. The enclosing form lays out at its new height.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 14],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                    "MacButton": [.body: 14],
                    "MacIconButton": [.body: 7],
                    "MacInlineField": [.body: 14],
                    "MacMenuOpener": [.body: 4],
                    "MacReleaseFields": [.body: 2],
                    "MediaCountsEditor": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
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

    static let addReleaseDiscogsDetailExceptions = exceptions(
        of: .releaseEditor(.addReleaseDiscogsDetail),
        [
            (
                "The menu closes and the card lays out the new detail and its Remove button.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 14],
                    "DiscogsDetailsEditor": [.body: 2],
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

    static let editReleasePressingYearExceptions = exceptions(
        of: .releaseEditor(.editReleasePressingYear),
        [
            (
                "The fields receive the replacement form after Return commits the pressing year.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let setReleaseStatusExceptions = exceptions(
        of: .releaseEditor(.setReleaseStatus),
        [
            (
                "The menu closes and the inline fields receive the form with the selected status.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let addReleaseMediumExceptions = exceptions(
        of: .releaseEditor(.addReleaseMedium),
        [
            (
                "The menu closes and the pressing fields lay out with the added carrier and its stepper.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 14],
                    "MacButton": [.body: 19],
                    "MacIconButton": [.body: 9],
                    "MacInlineField": [.body: 14],
                    "MacMenuOpener": [.body: 5],
                    "MacReleaseFields": [.body: 2],
                    "MacStepper": [.body: 3],
                    "MediaCountsEditor": [.body: 2],
                    "MediumCountRow": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let typeInALabelAfterARefusedRemovalTurns = TurnException(
        interaction: .releaseEditor(.typeInALabelAfterARefusedRemoval),
        turns: 8,
        reason:
            "The refusal's line, the typed name, the last label's removal and Return each reach the window in turns of their own."
    )

    static let typeInALabelAfterARefusedRemovalExceptions = exceptions(
        of: .releaseEditor(.typeInALabelAfterARefusedRemoval),
        [
            (
                "Core refuses the first removal, which shows why under the action row. The typed name and the last label's removal then each change the form, which draws its rows and controls again.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 13],
                    "IconHoverButtonStyle.Hovering": [.body: 4],
                    "MacButton": [.body: 23],
                    "MacIconButton": [.body: 6],
                    "MacInlineField": [.body: 12],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditControls": [.body: 6],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )
}
