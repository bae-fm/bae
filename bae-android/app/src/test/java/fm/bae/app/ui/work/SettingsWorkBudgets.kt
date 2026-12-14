package fm.bae.app.ui.work

/**
 * The work the settings, transfers and storage interactions do: an entry for each composable over its default, which
 * the budget table adds to its own.
 */

internal val settingsExceptions: List<WorkBudgets.Exception> =
    listOf(
        WorkBudgets.Exception("AndroidRow", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 8, MEASURED),
        WorkBudgets.Exception("AndroidSettingsList", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("SettingsMenu", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("SettingsScreen", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("Subtitle", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 7, MEASURED),
        WorkBudgets.Exception("ReleasesBody", Interaction.OPEN_RELEASES, Work.COMPOSITIONS, 4, MEASURED),
        WorkBudgets.Exception("AndroidRow", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 8, MEASURED),
        WorkBudgets.Exception("AndroidSettingsList", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("SettingsMenu", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("SettingsScreen", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("Subtitle", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 7, MEASURED),
        WorkBudgets.Exception("SyncDialogs", Interaction.SAVE_S3_KEY, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("LoadedStorage", Interaction.SET_CACHE_LIMIT, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("AndroidMenu", Interaction.SET_CAST_CONVERSION, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("AndroidRow", Interaction.SET_CAST_CONVERSION, Work.COMPOSITIONS, 4, MEASURED),
        WorkBudgets.Exception("CastTranscodeFormatPicker", Interaction.SET_CAST_CONVERSION, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("ConcurrencyRow", Interaction.SET_PINS_AT_ONCE, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("AndroidMenu", Interaction.SET_RESUME_COUNTDOWN, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("AndroidRow", Interaction.SET_RESUME_COUNTDOWN, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("SidePauseCountdownPicker", Interaction.SET_RESUME_COUNTDOWN, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("AppearancePicker", Interaction.SET_THEME, Work.COMPOSITIONS, 4, MEASURED),
        WorkBudgets.Exception("AppearancePicker", Interaction.SET_TONE, Work.COMPOSITIONS, 4, MEASURED),
        WorkBudgets.Exception("AndroidRow", Interaction.TOGGLE_PAUSE_BETWEEN_SIDES, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("AndroidRow", Interaction.TOGGLE_PLAY_ON, Work.COMPOSITIONS, 4, MEASURED),
        WorkBudgets.Exception("AndroidRow", Interaction.TOGGLE_RESTORE_ON_LAUNCH, Work.COMPOSITIONS, 2, MEASURED),
    )

internal val settingsFrameExceptions: List<WorkBudgets.FrameException> =
    listOf(
        WorkBudgets.FrameException(Interaction.OPEN_ABOUT, 2, MEASURED),
        WorkBudgets.FrameException(Interaction.OPEN_APPEARANCE, 2, MEASURED),
        WorkBudgets.FrameException(Interaction.OPEN_PLAYBACK, 2, MEASURED),
        WorkBudgets.FrameException(Interaction.OPEN_RELEASES, 4, MEASURED),
        WorkBudgets.FrameException(Interaction.OPEN_S3_KEY_REPLACEMENT, 4, MEASURED),
        WorkBudgets.FrameException(Interaction.OPEN_SETTINGS, 6, MEASURED),
        WorkBudgets.FrameException(Interaction.OPEN_STORAGE, 3, MEASURED),
        WorkBudgets.FrameException(Interaction.OPEN_TRANSFERS, 2, MEASURED),
        WorkBudgets.FrameException(Interaction.SAVE_S3_KEY, 2, MEASURED),
        WorkBudgets.FrameException(Interaction.SET_CACHE_LIMIT, 3, MEASURED),
        WorkBudgets.FrameException(Interaction.SET_CAST_CONVERSION, 7, MENU_THEN_STORED_CHOICE),
        WorkBudgets.FrameException(Interaction.SET_RESUME_COUNTDOWN, 7, MENU_THEN_STORED_CHOICE),
        WorkBudgets.FrameException(Interaction.SET_THEME, 4, MEASURED),
        WorkBudgets.FrameException(Interaction.SET_TONE, 4, MEASURED),
    )
