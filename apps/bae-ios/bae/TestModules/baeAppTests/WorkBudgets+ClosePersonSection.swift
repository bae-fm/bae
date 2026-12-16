extension WorkBudgets {
    static let closePersonSectionTurns = TurnException(
        interaction: .closePersonSection,
        turns: 5,
        reason:
            "The pop restores the person page, which reopens the reads whose rows disappeared under the section screen."
    )

    static let closePersonSectionExceptions = exceptions(
        of: .closePersonSection,
        [
            (
                "The pop restores the person page, which reopens the reads whose rows disappeared under the section screen.",
                ["IosPersonPage": [.body: 3]]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 5]]
            ),
            (
                "The list runs before its task opens the read and again when the list becomes available.",
                ["PaginatedListContainer": [.body: 3]]
            ),
            (
                "The section’s list draws placeholders as its count answers and then replaces them with the arriving rows.",
                ["PersonRowList": [.body: 3]]
            ),
        ]
    )
}
