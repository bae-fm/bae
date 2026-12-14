import BaeKitViews

extension WorkBudgets {
    static let changeAlbumDetailTurns = TurnException(
        interaction: .changeAlbumDetail,
        turns: 6,
        reason:
            "SwiftUI lays out the form in up to two turns for each of the selection, the write's return and the saved value"
    )

    static let changeAlbumDetailExceptions = exceptions(
        of: .changeAlbumDetail,
        [
            (
                "the choice and its radio marks draw the pending selection, then follow the stored configuration as the write returns and the read answers",
                [
                    "AlbumDetailChoice": [.body: 3],
                    "MacPictureChoice": [.body: 3],
                    "MacRadioMark": [.body: 6],
                ]
            ),
            (
                "the form measures the choice and its alignment in each pass, and the choice measures both sketches and their marks",
                [
                    "AlbumDetailChoice": [
                        .size: 96, .placement: 9, .alignment: 153,
                    ],
                    "MacPictureChoice": [
                        .size: 96, .placement: 9, .alignment: 153,
                    ],
                    "MacAlbumSketch": [.size: 699, .alignment: 813],
                    "MacRadioMark": [.size: 345, .alignment: 810],
                ]
            ),
            (
                "the form measures the other rows and their guides in the same passes",
                [
                    "AppearanceSettingsTab": [
                        .size: 18, .placement: 9, .alignment: 30,
                    ],
                    "MacAccentPicker": [.size: 129, .alignment: 174],
                    "MacBoxRows": [.size: 24, .placement: 9, .alignment: 33],
                    "MacHairline": [.size: 54, .alignment: 99],
                    "MacPageHeading": [.size: 24, .alignment: 42],
                    "MacPopUpButton": [.size: 162, .alignment: 270],
                    "SettingsFormSection": [
                        .size: 24, .placement: 9, .alignment: 33,
                    ],
                    "SettingsPane": [.size: 21, .placement: 9, .alignment: 30],
                ]
            ),
            (
                "in the whole Settings window, the window measures its sidebar and pane again as the choice changes",
                [
                    "MacSettingsSidebar": [.size: 36, .alignment: 24],
                    "SettingsWindowLayout": [
                        .size: 6, .placement: 6, .alignment: 12,
                    ],
                ]
            ),
            (
                "the window measures itself again as the choice changes, and once more when a refused write's alert sheet attaches to it",
                [
                    "MacSettingsWindow": [
                        .size: 15, .placement: 6, .alignment: 15,
                    ]
                ]
            ),
        ]
    )
}
