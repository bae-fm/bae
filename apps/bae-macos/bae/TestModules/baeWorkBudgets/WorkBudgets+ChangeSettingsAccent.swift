import BaeKitViews

extension WorkBudgets {
    static let changeSettingsAccentExceptions = exceptions(
        of: .changeSettingsAccent,
        [
            (
                "The picker redraws its swatch ring and name as the active window adopts the new accent.",
                [
                    "MacAccentPicker": [.body: 2]
                ]
            )
        ]
    )
}
