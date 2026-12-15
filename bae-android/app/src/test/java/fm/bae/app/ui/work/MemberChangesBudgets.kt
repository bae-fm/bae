package fm.bae.app.ui.work

/**
 * The budget entries of a second person's and a second device's interactions on People and devices, of the join
 * request's dialog and of the person's picture, which [WorkBudgets] adds to its own, each at the count measured in its
 * interaction.
 */
internal object MemberChangesBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AdminChangeRow", Interaction.APPROVE_JOIN_REQUEST, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangesList", Interaction.APPROVE_JOIN_REQUEST, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidMenu", Interaction.ASK_TO_REMOVE_DEVICE, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AdminChangeRow", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangesList", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangeRow", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangesList", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidButton", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 3, ROLE_BUTTON_NEW_ACTION),
            WorkBudgets.Exception("AndroidRow", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 6, PERSON_PAGE_ROWS),
            WorkBudgets.Exception("RoleToggle", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, ROLE_TOGGLE_CHANGES),
            WorkBudgets.Exception("Subtitle", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, ROLE_LINE_CHANGES),
            WorkBudgets.Exception("AdminChangeRow", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangesList", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidButton", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 3, ROLE_BUTTON_NEW_ACTION),
            WorkBudgets.Exception("AndroidRow", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 6, PERSON_PAGE_ROWS),
            WorkBudgets.Exception("RoleToggle", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, ROLE_TOGGLE_CHANGES),
            WorkBudgets.Exception("Subtitle", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, ROLE_LINE_CHANGES),
            WorkBudgets.Exception("AndroidRow", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("PictureRows", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("AndroidRow", Interaction.SET_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("Avatar", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, AVATAR_NEW_PICTURE),
            WorkBudgets.Exception("ImageSlot", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ARRIVES),
            WorkBudgets.Exception("WaitingRequestShown", Interaction.CLOSE_JOIN_REQUEST, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("WaitingRequestShown", Interaction.REOPEN_JOIN_REQUEST, Work.COMPOSITIONS, 2, SHOWS_DIALOG_WHILE_SET),
            WorkBudgets.Exception("PictureRows", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("SlotContent", Interaction.SET_PICTURE, Work.COMPOSITIONS, 3, PICTURE_ARRIVES),
            WorkBudgets.Exception("YouCard", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, YOU_CARD_SHOWS_PICTURE),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_DEVICE, 5, RUNS_FOR_EACH_STATE),
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_PERSON, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_MEMBER_PAGE, 4, RUNS_AS_EACH_READ_ANSWERS),
        )
}
