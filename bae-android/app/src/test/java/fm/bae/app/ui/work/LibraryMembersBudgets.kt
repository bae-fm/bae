package fm.bae.app.ui.work

/**
 * The budget entries of the Library page, People and devices, their dialogs and the Sync page's restore code, which
 * [WorkBudgets] adds to its own, each at the count measured in its interaction.
 */
internal object LibraryMembersBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AddDeviceBody", Interaction.ADD_DEVICE, Work.COMPOSITIONS, 2, DIALOG_STATES),
            WorkBudgets.Exception("AddDeviceDialog", Interaction.ADD_DEVICE, Work.COMPOSITIONS, 2, DIALOG_STATES),
            WorkBudgets.Exception("AddDeviceDialogContent", Interaction.ADD_DEVICE, Work.COMPOSITIONS, 2, DIALOG_STATES),
            WorkBudgets.Exception("InviteDialogsShown", Interaction.CLOSE_INVITE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("InviteDialogsShown", Interaction.CONFIRM_INVITE_CANCEL, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidButton", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 5, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("AndroidRow", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, INVITE_ROW_NEW_ACTION),
            WorkBudgets.Exception("DialogActionButton", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("InviteCodeDialog", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, DIALOG_STATES),
            WorkBudgets.Exception("InviteDialogsShown", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("InviteRow", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("InviteShownContent", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, DIALOG_STATES),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PeopleCard", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("PeopleHome", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception(
                "AndroidSettingsLibrary",
                Interaction.OPEN_LIBRARY_SETTINGS,
                Work.COMPOSITIONS,
                5,
                RUNS_AS_EACH_READ_ANSWERS,
            ),
            WorkBudgets.Exception(
                "LibrarySettingsScreen",
                Interaction.OPEN_LIBRARY_SETTINGS,
                Work.COMPOSITIONS,
                5,
                RUNS_AS_EACH_READ_ANSWERS,
            ),
            WorkBudgets.Exception(
                "AndroidRestoreCode",
                Interaction.OPEN_SYNC_FROM_LIBRARY,
                Work.COMPOSITIONS,
                3,
                RUNS_AS_EACH_READ_ANSWERS,
            ),
            WorkBudgets.Exception(
                "AndroidSettingsSync",
                Interaction.OPEN_SYNC_FROM_LIBRARY,
                Work.COMPOSITIONS,
                3,
                RUNS_AS_EACH_READ_ANSWERS,
            ),
            WorkBudgets.Exception("SyncScreen", Interaction.OPEN_SYNC_FROM_LIBRARY, Work.COMPOSITIONS, 3, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.Exception("AdminChangeRow", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangesList", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidButton", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 4, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("AndroidRow", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 4, LIBRARY_PAGE_READS),
            WorkBudgets.Exception("AndroidSettingsLibrary", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidTextField", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 2, FIELD_SHOWS_TYPED),
            WorkBudgets.Exception("DialogActionButton", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("LibrarySettingsScreen", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 7, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("Subtitle", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 3, LIBRARY_PAGE_READS),
            WorkBudgets.Exception("AndroidButton", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("AndroidRow", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, NAME_AND_INITIALS),
            WorkBudgets.Exception("AndroidTextField", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, FIELD_SHOWS_TYPED),
            WorkBudgets.Exception("DialogActionButton", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("YouCard", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("InviteDialogsShown", Interaction.REOPEN_INVITE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("YouCard", Interaction.SET_LISTENING_HISTORY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidRow", Interaction.SET_RATING_SYSTEM, Work.COMPOSITIONS, 4, PICK_THEN_STORED),
            WorkBudgets.Exception("RatingSystemRow", Interaction.SET_RATING_SYSTEM, Work.COMPOSITIONS, 4, PICK_THEN_STORED),
            WorkBudgets.Exception("Subtitle", Interaction.SET_RATING_SYSTEM, Work.COMPOSITIONS, 4, PICK_THEN_STORED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ADD_DEVICE, 3, RUNS_FOR_EACH_STATE),
            WorkBudgets.FrameException(Interaction.OPEN_DEVICES, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_INVITE, 4, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.FrameException(Interaction.OPEN_SYNC_FROM_LIBRARY, 4, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.FrameException(Interaction.SET_LISTENING_HISTORY, 6, RUNS_FOR_EACH_STATE),
            WorkBudgets.FrameException(Interaction.SET_RATING_SYSTEM, 36, SHEET_SLIDES_UP),
        )
}
