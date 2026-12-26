package fm.bae.app.ui.work

/**
 * The budget entries of the Library page, People and devices, their dialogs and the Sync page's restore code, which
 * [WorkBudgets] adds to its own, each at the count measured in its interaction.
 */
internal object LibraryMembersBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AddDeviceBody", Interaction.ADD_DEVICE, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AndroidButton", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 5, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("DialogActionButton", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("ShownInviteDialog", Interaction.CREATE_INVITE, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("ShownInviteDialog", Interaction.CLOSE_INVITE, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("ShownInviteDialog", Interaction.CONFIRM_INVITE_CANCEL, Work.COMPOSITIONS, 3, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("ShownInviteDialog", Interaction.REOPEN_INVITE, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("ShownInviteDialog", Interaction.OPEN_UNREAD_INVITE, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("RenameDialog", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, FIELD_SHOWS_TYPED),
            WorkBudgets.Exception("YouDialogs", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("YouDialogs", Interaction.SET_LISTENING_HISTORY, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("AndroidButton", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 4, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("AndroidTextField", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 2, FIELD_SHOWS_TYPED),
            WorkBudgets.Exception("DialogActionButton", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("RenameLibraryHost", Interaction.RENAME_LIBRARY, Work.COMPOSITIONS, 2, DIALOG_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidButton", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("AndroidRow", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, NAME_AND_INITIALS),
            WorkBudgets.Exception("AndroidTextField", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 2, FIELD_SHOWS_TYPED),
            WorkBudgets.Exception("DialogActionButton", Interaction.RENAME_PERSON, Work.COMPOSITIONS, 3, ACTION_OFF_WHILE_SAVED),
            WorkBudgets.Exception("AndroidRow", Interaction.SET_RATING_SYSTEM, Work.COMPOSITIONS, 2, PICK_THEN_STORED),
            WorkBudgets.Exception("RatingSystemRow", Interaction.SET_RATING_SYSTEM, Work.COMPOSITIONS, 3, PICK_THEN_STORED),
            WorkBudgets.Exception("NameRow", Interaction.OPEN_LIBRARY_SETTINGS, Work.COMPOSITIONS, 2, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.Exception("PeopleRow", Interaction.OPEN_LIBRARY_SETTINGS, Work.COMPOSITIONS, 2, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.Exception("AndroidRestoreCode", Interaction.OPEN_SYNC_FROM_LIBRARY, Work.COMPOSITIONS, 2, RESTORE_CODE_IS_MADE),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(
                Interaction.RENAME_PERSON,
                5,
                "The dialog opens, updates its field, disables Save, and closes as the new name arrives.",
            ),
            WorkBudgets.FrameException(Interaction.OPEN_DEVICES, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_INVITE, 4, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.FrameException(Interaction.OPEN_SYNC_FROM_LIBRARY, 3, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.FrameException(Interaction.SET_LISTENING_HISTORY, 6, RUNS_FOR_EACH_STATE),
            WorkBudgets.FrameException(Interaction.SET_RATING_SYSTEM, 35, SHEET_SLIDES_UP),
        )
}
