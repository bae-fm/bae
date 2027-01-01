import BaeKitViews

extension WorkBudgets {
    /// Why an interaction that opens one of bae's menus lays out in a turn
    /// more than the window alone takes.
    static let menuPanelTurn =
        "the menu's panel lays out in a turn of its own as it opens"

    /// The interactions that open one of bae's menus and change the window
    /// in its default turns.
    static let menuChoiceTurns: [TurnException] = [
        Interaction.settings(.changeSettingsCastFormat),
        .settings(.changeSettingsDownloadLimit),
        .saveFormat(.changeBitDepth),
        .saveFormat(.changeBitrate),
        .settings(.changeSettingsSideCountdown),
        .settings(.changeSettingsSubsonicNetwork),
        .settings(.changeSettingsTheme),
        .settings(.changeSettingsThemeBesideTheLibrary),
        .settings(.changeSettingsTone),
        .settings(.changeSettingsUploadLimit),
        .settings(.disconnectSettingsReceiver),
        .importSettings(.changeDestination),
        .queueAndPlaylists(.newPlaylistWithTrack),
        .history(.playFromHistoryMenu),
        .queueAndPlaylists(.removePlaylistEntry),
        .queueAndPlaylists(.showPlaylistReadFailure),
        .syncPage(.changeServedNetwork),
    ]
    .map {
        TurnException(
            interaction: $0,
            turns: layoutTurns + 1,
            reason: menuPanelTurn
        )
    }
}
