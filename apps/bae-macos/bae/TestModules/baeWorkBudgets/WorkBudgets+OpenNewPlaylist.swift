import BaeKitViews

extension WorkBudgets {
    static let openNewPlaylistExceptions = exceptions(
        of: .queueAndPlaylists(.openNewPlaylist),
        [
            (
                "the + draws pressed and released under the pointer",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 2]
                ]
            ),
            (
                "the window's controls run their bodies again as a sheet opens over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 8]
                ]
            ),
        ]
    )
}
