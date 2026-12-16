package fm.bae.app.ui.work

/**
 * The measured work of member pages, device removal, join requests and profile pictures.
 */
internal object MemberChangesBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidMenu", Interaction.ASK_TO_REMOVE_DEVICE, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidRow", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 6, ROLE_CHANGE_ROWS),
            WorkBudgets.Exception("RoleCard", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, ROLE_CHANGE_ROWS),
            WorkBudgets.Exception("AndroidRow", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 6, ROLE_CHANGE_ROWS),
            WorkBudgets.Exception("RoleCard", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, ROLE_CHANGE_ROWS),
            WorkBudgets.Exception("WaitingRequestShown", Interaction.CLOSE_JOIN_REQUEST, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("WaitingRequestShown", Interaction.REOPEN_JOIN_REQUEST, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("AndroidRow", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 4, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("PictureRows", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("AndroidRow", Interaction.SET_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("PictureRows", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_DEVICE, 5, DEVICE_MENU_THEN_REMOVAL),
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_PERSON, 2, MEMBER_ROW_THEN_REMOVAL),
            WorkBudgets.FrameException(Interaction.OPEN_MEMBER_PAGE, 4, RUNS_AS_EACH_READ_ANSWERS),
        )
}

private const val ROLE_CHANGE_ROWS =
    "the member read updates the role card, and the change read adds the finished change and its Dismiss button"

private const val DEVICE_MENU_THEN_REMOVAL =
    "the menu opens and then closes as the removal confirmation appears"

private const val MEMBER_ROW_THEN_REMOVAL =
    "the member page places the removal row, then the confirmation lays out in its own window"
