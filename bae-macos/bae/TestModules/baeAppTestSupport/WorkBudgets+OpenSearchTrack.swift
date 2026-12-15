import BaeKitViews

extension WorkBudgets {
    static let openSearchTrackTurns = TurnException(
        interaction: .openSearchTrack,
        turns: 8,
        reason:
            "the window lays out as the card closes, as the grid scrolls to the album, as its detail opens and as the track's row flashes"
    )
    static let openSearchTrackExceptions = exceptions(
        of: .openSearchTrack,
        [
            (
                "the views of the grid and its detail draw again as the reveal scrolls, opens the detail and marks the track",
                [
                    "AlbumExpansionSlot": [.body: 2],
                    "MacAlbumGrid": [.body: 4],
                    "ModalHosted": [.body: 8],
                ]
            ),
            (
                "each cover or picture shows its placeholder until its picture decodes, and the detail's cover draws again when the reveal ends",
                [
                    "Artwork": [.body: 3]
                ]
            ),
            (
                "the detail draws again when the reveal ends, as the grid builds the detail's slot anew with no track to reveal",
                [
                    "AlbumDetailView": [.body: 2],
                    "LinkedNamesText": [.body: 2],
                    "MacAlbumActions": [.body: 2],
                    "MacAlbumHeader": [.body: 2],
                    "MacAlbumHeaderContainer": [.body: 2],
                    "MacAlbumPanel": [.body: 2],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacTrackColumns": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 2],
                    "ShadowedFace": [.body: 62],
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacButton": [.body: 7],
                    "MacMenuOpener": [.body: 5],
                ]
            ),
            (
                "picking a result empties the search field, closes the card and gives up the keyboard, and the title bar draws for each",
                [
                    "MacSearchField": [.body: 3],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "each row draws as the detail builds it, and again as the reveal of its track changes what the rows read",
                [
                    "MacTrackRow": [.body: 62],
                    "TrackRowView": [.body: 62],
                ]
            ),
        ]
    )
}
