import BaeKitViews

extension WorkBudgets {
    /// Why an interaction that opens one of bae's menus lays out in a turn
    /// more than the window alone takes.
    static let menuPanelTurn =
        "the menu's panel lays out in a turn of its own as it opens"

    /// The interactions that open one of bae's menus and change the window
    /// in its default turns.
    static let menuChoiceTurns: [TurnException] = [
        Interaction.changeSettingsCastFormat,
        .changeSettingsDownloadLimit,
        .saveFormat(.changeBitDepth),
        .saveFormat(.changeBitrate),
        .changeSettingsSideCountdown,
        .changeSettingsSubsonicNetwork,
        .changeSettingsTheme,
        .changeSettingsThemeBesideTheLibrary,
        .changeSettingsTone,
        .changeSettingsUploadLimit,
        .disconnectSettingsReceiver,
        .importSettings(.changeDestination),
        .newPlaylistWithTrack,
        .playFromHistoryMenu,
        .removePlaylistEntry,
        .showPlaylistReadFailure,
    ]
    .map {
        TurnException(
            interaction: $0,
            turns: layoutTurns + 1,
            reason: menuPanelTurn
        )
    }
}
