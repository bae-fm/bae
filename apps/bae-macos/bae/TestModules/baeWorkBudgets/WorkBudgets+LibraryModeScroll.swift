import BaeKitViews

extension WorkBudgets {
    static let showComposersAfterArtistScroll = firstComposerVisit(
        .libraryGrid(.showComposersAfterArtistScroll)
    )
    static let showEmptyComposers = firstComposerVisit(
        .libraryGrid(.showEmptyComposers)
    )
    static let showUnreadableComposers = firstComposerVisit(
        .libraryGrid(.showUnreadableComposers)
    )

    /// The composers list opens on its first visit, so the Library updates
    /// when the person chooses it and again when the list answers.
    private static func firstComposerVisit(_ interaction: Interaction)
        -> (turns: TurnException, views: [Exception])
    {
        (
            TurnException(
                interaction: interaction,
                turns: 4,
                reason:
                    "The window lays out as the view changes and as the list reads answer."
            ),
            exceptions(
                of: interaction,
                [
                    (
                        "The Library redraws when the person chooses Composers and when its list answers.",
                        ["LibraryView": [.body: 2]]
                    )
                ]
            )
        )
    }
}
