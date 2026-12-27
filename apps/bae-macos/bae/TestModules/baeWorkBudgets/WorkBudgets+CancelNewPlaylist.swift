import BaeKitViews

extension WorkBudgets {

    static let cancelNewPlaylistExceptions = exceptions(
        of: .queueAndPlaylists(.cancelNewPlaylist),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 6]
                ]
            )
        ]
    )
}
