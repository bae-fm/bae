extension WorkBudgets {
    static let openPersonDiscogsSearchExceptions = exceptions(
        of: .personDiscogs(.openSearchWithNoKey),
        [
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSegmentedControl": [.body: 2], "IosSourceField": [.body: 6],
                    "IosTextField": [.body: 3],
                ]
            ),
            (
                "The link sheet runs again, with its sheet's frame, when the catalog reports that it needs a key.",
                ["IosSheet": [.body: 2], "PersonLinkSheet": [.body: 2]]
            ),
        ]
    )
}
