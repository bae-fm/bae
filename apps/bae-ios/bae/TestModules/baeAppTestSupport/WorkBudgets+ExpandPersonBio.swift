extension WorkBudgets {
    static let expandPersonBioExceptions = exceptions(
        of: .expandPersonBio,
        [
            (
                "Expanding the bio changes the measured header height and removes the More button.",
                ["IosPersonBio": [.body: 2]]
            )
        ]
    )
}
