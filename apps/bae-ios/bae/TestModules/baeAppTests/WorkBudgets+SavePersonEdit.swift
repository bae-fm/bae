extension WorkBudgets {
    static let savePersonEditTurns = TurnException(
        interaction: .savePersonEdit,
        turns: 4,
        reason: "The editor dismisses and the head read updates the page with the saved name."
    )

    static let savePersonEditExceptions = exceptions(
        of: .savePersonEdit,
        [
            (
                "The editor dismisses and the head read updates the page with the saved name.",
                [
                    "IosDetailScreen": [.body: 2], "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 2], "IosPersonPage": [.body: 2], "IosScreen": [.body: 2],
                    "PersonPage": [.body: 2], "PersonPageReads": [.body: 2],
                ]
            ),
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSegmentedControl": [.body: 2], "IosSourceField": [.body: 6],
                    "IosTextField": [.body: 2],
                ]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 4]]
            ),
        ]
    )
}
