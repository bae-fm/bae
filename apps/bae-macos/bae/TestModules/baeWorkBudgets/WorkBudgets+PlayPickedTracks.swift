import BaeKitViews

extension WorkBudgets {
    static let playPickedTracksTurns = TurnException(
        interaction: .playPickedTracks,
        turns: 12,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays, and the picks clear; some runs split the steps over two turns more"
    )

    static let playPickedTracksExceptions = exceptions(
        of: .playPickedTracks,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 17],
                    "MacCheckbox": [.body: 4],
                    "MacIconButton": [.body: 6],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 8],
                ]
            ),
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays, and the picks clear",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 11],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacCloseButton": [.body: 3],
                    "MacHeadArtists": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacQueueRow": [.body: 4],
                    "QueueEntryRowView": [.body: 4],
                    "MacTrackColumns": [.body: 3],
                    "NowPlayingStrip": [.body: 2],
                    "PlaybackProgressView": [.body: 2],
                    "QueueAddBadge": [.body: 3],
                    "QueueTabContainer": [.body: 5],
                    "QueueTabContent": [.body: 3],
                ]
            ),
        ]
    )
}
