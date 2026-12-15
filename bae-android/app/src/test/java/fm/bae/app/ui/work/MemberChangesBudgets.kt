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
            WorkBudgets.Exception("DevicesRow", Interaction.APPROVE_JOIN_REQUEST, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.APPROVE_JOIN_REQUEST, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("PeopleCard", Interaction.APPROVE_JOIN_REQUEST, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("PeopleHome", Interaction.APPROVE_JOIN_REQUEST, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("YouCard", Interaction.APPROVE_JOIN_REQUEST, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidMenu", Interaction.ASK_TO_REMOVE_DEVICE, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMoreMenu", Interaction.ASK_TO_REMOVE_DEVICE, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("InviteDialogsShown", Interaction.CLOSE_JOIN_REQUEST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.CONFIRM_CUT_OFF_TOO_EARLY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("MembersDialogsShown", Interaction.CONFIRM_CUT_OFF_TOO_EARLY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.CONFIRM_DEVICE_REMOVAL, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AdminChangeRow", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AdminChangesList", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSettingsPeople", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("DevicesRow", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("PeopleCard", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("PeopleContent", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("PeopleHome", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("YouCard", Interaction.CONFIRM_PERSON_REMOVAL, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangeRow", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangesList", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidButton", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 3, ROLE_BUTTON_NEW_ACTION),
            WorkBudgets.Exception("AndroidIconButton", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, PEOPLE_BACK_NEW_ACTION),
            WorkBudgets.Exception("AndroidRow", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 6, PERSON_PAGE_ROWS),
            WorkBudgets.Exception("DevicesCard", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("MemberPage", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonPage", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("RemoveDeviceButton", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("RoleToggle", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("Subtitle", Interaction.MAKE_ADMIN, Work.COMPOSITIONS, 2, ROLE_LINE_CHANGES),
            WorkBudgets.Exception("AdminChangeRow", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AdminChangesList", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("AndroidButton", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 3, ROLE_BUTTON_NEW_ACTION),
            WorkBudgets.Exception("AndroidIconButton", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, PEOPLE_BACK_NEW_ACTION),
            WorkBudgets.Exception("AndroidRow", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 6, PERSON_PAGE_ROWS),
            WorkBudgets.Exception("DevicesCard", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("MemberPage", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonPage", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("RemoveDeviceButton", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("RoleToggle", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("Subtitle", Interaction.MAKE_MEMBER, Work.COMPOSITIONS, 2, ROLE_LINE_CHANGES),
            WorkBudgets.Exception("AndroidSettingsPerson", Interaction.OPEN_MEMBER_PAGE, Work.COMPOSITIONS, 2, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.Exception("MemberPage", Interaction.OPEN_MEMBER_PAGE, Work.COMPOSITIONS, 3, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.Exception("PersonPage", Interaction.OPEN_MEMBER_PAGE, Work.COMPOSITIONS, 2, RUNS_AS_EACH_READ_ANSWERS),
            WorkBudgets.Exception("AndroidRow", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PictureRows", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("InviteDialogsShown", Interaction.REOPEN_JOIN_REQUEST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("ActivityDismissalsPruned", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidRow", Interaction.SET_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("Avatar", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, AVATAR_NEW_PICTURE),
            WorkBudgets.Exception("ImageSlot", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ARRIVES),
            WorkBudgets.Exception("LoadedPeoplePage", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PeopleContent", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PeopleHome", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
            WorkBudgets.Exception("PictureRows", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("SlotContent", Interaction.SET_PICTURE, Work.COMPOSITIONS, 3, PICTURE_ARRIVES),
            WorkBudgets.Exception("YouCard", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_STATE),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_DEVICE, 5, RUNS_FOR_EACH_STATE),
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_PERSON, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_MEMBER_PAGE, 4, RUNS_AS_EACH_READ_ANSWERS),
        )
}
