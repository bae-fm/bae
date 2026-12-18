import BaeKitViews

extension WorkBudgets {
    static let newPlaylistWithTrackExceptions = exceptions(
        of: .newPlaylistWithTrack,
        [
            (
                "the name field runs its body again to draw its focus ring as the opened sheet gives it the keys",
                [
                    "BoxedField": [.body: 2]
                ]
            )
        ]
    )
}
