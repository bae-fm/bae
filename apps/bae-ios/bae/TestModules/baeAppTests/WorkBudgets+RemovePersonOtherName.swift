extension WorkBudgets {
    static let removePersonOtherNameExceptions = exceptions(
        of: .removePersonOtherName,
        [
            (
                "Removing the other-name row changes the edit body that supplies the controls.",
                ["IosSegmentedControl": [.body: 2], "IosTextField": [.body: 2]]
            ),
            (
                "Removing the other-name row changes the edit body that supplies each source field.",
                ["IosSourceField": [.body: 6]]
            ),
        ]
    )
}
