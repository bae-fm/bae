extension WorkBudgets {
    static let openPersonDiscogsSearchTurns = TurnException(
        interaction: .openPersonDiscogsSearch,
        turns: 4,
        reason:
            "The link sheet opens and measures its content again when the catalog reports that it needs a key."
    )

    static let openPersonDiscogsSearchExceptions = exceptions(
        of: .openPersonDiscogsSearch,
        [
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSegmentedControl": [.body: 2], "IosSourceField": [.body: 6],
                    "IosTextField": [.body: 3],
                ]
            ),
            (
                "The link sheet opens and measures its content again when the catalog reports that it needs a key.",
                ["IosSheet": [.body: 4], "PersonLinkSheet": [.body: 6]]
            ),
        ]
    )
}
