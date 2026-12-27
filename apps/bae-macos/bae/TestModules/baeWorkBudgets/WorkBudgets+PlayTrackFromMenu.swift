import BaeKitViews

extension WorkBudgets {
    static let playTrackFromMenuTurns = TurnException(
        interaction: .albumDetail(.playTrackFromMenu),
        turns: 11,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays; some runs split the steps over two turns more"
    )

    static let playTrackFromMenuExceptions = exceptions(
        of: .albumDetail(.playTrackFromMenu),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 17],
                    "MacCheckbox": [.body: 4],
                    "MacIconButton": [.body: 4],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays",
                [
                    "AlbumDetailView": [.body: 3],
                    // a ceiling: the highest of the runs, whose counts differ
                    "Artwork": [.body: 7],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacCloseButton": [.body: 3],
                    "MacHeadArtists": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    // the picker marks the playing release with a speaker
                    "MacReleasePicker": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacTrackColumns": [.body: 3],
                    "PlaybackProgressView": [.body: 2],
                ]
            ),
            (
                "the track column runs its body each time the track list hands it rows built from what plays",
                [
                    "VisibleTrackColumn": [.body: 2]
                ]
            ),
        ]
    )
}
