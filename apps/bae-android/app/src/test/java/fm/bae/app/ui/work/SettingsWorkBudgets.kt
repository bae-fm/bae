package fm.bae.app.ui.work

/**
 * The work the settings, transfers and storage interactions do: an entry for each composable over its default, which
 * the budget table adds to its own.
 */

internal val settingsExceptions: List<WorkBudgets.Exception> =
    listOf(
        WorkBudgets.Exception("ReleasesBody", Interaction.OPEN_RELEASES, Work.COMPOSITIONS, 2, BODY_WAITS_FOR_COUNT),
        WorkBudgets.Exception("SummaryRow", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 8, SETTINGS_ROWS_ANSWER),
        WorkBudgets.Exception("SummaryRow", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 8, SETTINGS_ROWS_ANSWER),
        WorkBudgets.Exception("ChoicesDialog", Interaction.SET_PINS_AT_ONCE, Work.COMPOSITIONS, 2, DIALOG_OPENS_AND_CLOSES),
        WorkBudgets.Exception("StorageDialogs", Interaction.SET_CACHE_LIMIT, Work.COMPOSITIONS, 2, DIALOG_OPENS_AND_CLOSES),
        WorkBudgets.Exception("AndroidRow", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 8, SETTINGS_ROWS_ANSWER),
        WorkBudgets.Exception("Subtitle", Interaction.BACK_FROM_SETTINGS_PAGE, Work.COMPOSITIONS, 7, SETTINGS_ROWS_ANSWER),
        WorkBudgets.Exception("AndroidRow", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 8, SETTINGS_ROWS_ANSWER),
        WorkBudgets.Exception("Subtitle", Interaction.OPEN_SETTINGS, Work.COMPOSITIONS, 7, SETTINGS_ROWS_ANSWER),
        WorkBudgets.Exception(
            "AndroidRadio",
            Interaction.SET_LOUDNESS,
            Work.COMPOSITIONS,
            2,
            "The chosen radio updates when the library returns its selection.",
        ),
        WorkBudgets.Exception(
            "StorageSection",
            Interaction.SAVE_S3_KEY,
            Work.COMPOSITIONS,
            2,
            "The storage section shows the new access key and then the save confirmation.",
        ),
        WorkBudgets.Exception("AndroidMenu", Interaction.SET_CAST_CONVERSION, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
        WorkBudgets.Exception("AndroidMenu", Interaction.SET_RESUME_COUNTDOWN, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
    ) +
        pairingExceptions(
            Interaction.PAIR_AIRPLAY_PIN_THEN_PASSWORD,
            "AndroidDialog",
            "AndroidDialogActions",
            "AndroidDialogContent",
            "AndroidPlaybackCastPin",
            "CastCodeRequest",
        ) +
        pairingExceptions(
            Interaction.PAIR_AIRPLAY_REFUSED_PIN,
            "AndroidButton",
            "AndroidDialog",
            "AndroidDialogActions",
            "AndroidDialogContent",
            "AndroidPinField",
            "AndroidPlaybackCastPin",
            "CastCodeRequest",
            "DialogActionButton",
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
        WorkBudgets.FrameException(Interaction.PAIR_AIRPLAY_PIN_THEN_PASSWORD, 4, PASSWORD_FIELD_REPLACES_PIN),
        WorkBudgets.FrameException(Interaction.SET_CAST_CONVERSION, 7, MENU_THEN_STORED_CHOICE),
        WorkBudgets.FrameException(Interaction.SET_RESUME_COUNTDOWN, 7, MENU_THEN_STORED_CHOICE),
        WorkBudgets.FrameException(Interaction.SET_THEME, 4, MEASURED),
        WorkBudgets.FrameException(Interaction.SET_TONE, 4, MEASURED),
    )

/** Each of [composables], which runs again as the pairing dialog goes on after [interaction]. */
private fun pairingExceptions(
    interaction: BudgetedInteraction,
    vararg composables: String,
): List<WorkBudgets.Exception> =
    composables.map {
        WorkBudgets.Exception(it, interaction, Work.COMPOSITIONS, 2, PAIRING_THEN_NEXT_REQUEST)
    }
