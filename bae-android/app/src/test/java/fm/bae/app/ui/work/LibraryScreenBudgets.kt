package fm.bae.app.ui.work

/**
 * The budget entries of the screens that list the device's libraries and welcome a device with none: the Libraries
 * screen and the welcome, which [WorkBudgets] adds to its own, each at the count measured in its interaction.
 */
internal object LibraryScreenBudgets {
    private const val EMITS_NO_NODE = "emits no node in this interaction or returns a value; it runs with each run of its caller"
    private const val MEASURED_OVER_DEFAULT = "the count measured in this interaction; no reason for work over the default is known"

    private const val VARIES_WITH_REMOVAL_STEPS =
        "the highest count measured: the removal reports its steps as a latest value, and how many reach the screen varies"

    val noRootNode: List<WorkBudgets.NoRootNode> =
        listOf(
            WorkBudgets.NoRootNode("AndroidMenuItemStyle", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("LibraryRemovalDialogs", Interaction.OPEN_LIBRARIES, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("RowContent", Interaction.OPEN_LIBRARIES, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("androidMenuColor", Interaction.OPEN_LIBRARIES, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("cardRowSurface", Interaction.OPEN_LIBRARIES, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.OPEN_LIBRARIES, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("libraryDetail", Interaction.OPEN_LIBRARIES, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenScope", Interaction.OPEN_LIBRARIES, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("title", Interaction.OPEN_LIBRARIES, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("ActivityDismissalsPruned", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidActivityButton", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidMenu", Interaction.SWITCH_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidNowPlayingBarContainer", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("PlaybackFailureSnackbar", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("SessionPictures", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("SessionScreen", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("androidMenuColor", Interaction.SWITCH_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.SWITCH_LIBRARY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberHeadingCollapse", Interaction.SWITCH_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberLibraryPage", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenScope", Interaction.SWITCH_LIBRARY, 4, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenSlots", Interaction.SWITCH_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("DialogScrim", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("LibraryRemovalDialogs", Interaction.LEAVE_OPEN_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("RowContent", Interaction.LEAVE_OPEN_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("SavedCodesContent", Interaction.LEAVE_OPEN_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("SavedCodesSection", Interaction.LEAVE_OPEN_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("androidMenuColor", Interaction.LEAVE_OPEN_LIBRARY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("cardRowSurface", Interaction.LEAVE_OPEN_LIBRARY, 4, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.LEAVE_OPEN_LIBRARY, 5, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("disabledContainer", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("disabledContent", Interaction.LEAVE_OPEN_LIBRARY, 4, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("filledColors", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("libraryDetail", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("outlineColor", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("outlinedColors", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScanRequest", Interaction.LEAVE_OPEN_LIBRARY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenScope", Interaction.LEAVE_OPEN_LIBRARY, 4, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("removalWords", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("removeLibraryParts", Interaction.LEAVE_OPEN_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("textColors", Interaction.LEAVE_OPEN_LIBRARY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("title", Interaction.LEAVE_OPEN_LIBRARY, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("ListedWelcome", Interaction.OPEN_ADD_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.OPEN_ADD_LIBRARY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("disabledContainer", Interaction.OPEN_ADD_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("disabledContent", Interaction.OPEN_ADD_LIBRARY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("filledColors", Interaction.OPEN_ADD_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("outlineColor", Interaction.OPEN_ADD_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("outlinedColors", Interaction.OPEN_ADD_LIBRARY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidMenu", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("LibraryRemovalDialogs", Interaction.CONFIRM_LIBRARY_REMOVAL, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("RowContent", Interaction.CONFIRM_LIBRARY_REMOVAL, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("SavedCodesContent", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("SavedCodesSection", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("androidMenuColor", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("cardRowSurface", Interaction.CONFIRM_LIBRARY_REMOVAL, 4, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.CONFIRM_LIBRARY_REMOVAL, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("disabledContainer", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("disabledContent", Interaction.CONFIRM_LIBRARY_REMOVAL, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("filledColors", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("libraryDetail", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("outlineColor", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("outlinedColors", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScanRequest", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenScope", Interaction.CONFIRM_LIBRARY_REMOVAL, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("title", Interaction.CONFIRM_LIBRARY_REMOVAL, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("CodeScreen", Interaction.OPEN_CODE_ENTRY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("CodeScreenContent", Interaction.OPEN_CODE_ENTRY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("DialogScrim", Interaction.OPEN_CODE_ENTRY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("EmptyWelcome", Interaction.OPEN_CODE_ENTRY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("RaisedLabelOnItsLinesTop", Interaction.OPEN_CODE_ENTRY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("WelcomeColumn", Interaction.OPEN_CODE_ENTRY, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.OPEN_CODE_ENTRY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("disabledContent", Interaction.OPEN_CODE_ENTRY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("textColors", Interaction.OPEN_CODE_ENTRY, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("CodeScreen", Interaction.ENTER_UNREADABLE_CODE, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("CodeScreenContent", Interaction.ENTER_UNREADABLE_CODE, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("EmptyWelcome", Interaction.ENTER_UNREADABLE_CODE, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("WelcomeColumn", Interaction.ENTER_UNREADABLE_CODE, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("glyphTint", Interaction.ENTER_UNREADABLE_CODE, 1, EMITS_NO_NODE),
        )

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidIconButton", Interaction.OPEN_LIBRARIES, Work.COMPOSITIONS, 6, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidMenu", Interaction.OPEN_LIBRARIES, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidIconButton", Interaction.SWITCH_LIBRARY, Work.COMPOSITIONS, 5, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidProgress", Interaction.SWITCH_LIBRARY, Work.COMPOSITIONS, 5, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidIconButton", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidMenu", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidProgress", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 6, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidRow", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 4, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidWelcomeLibraries", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 3, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("WelcomeLibrariesContent", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 3, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidCard", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.MEASURES, 8, VARIES_WITH_REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidCard", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.PLACEMENTS, 8, VARIES_WITH_REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidIconButton", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidProgress", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 7, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidRow", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 4, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception(
                "AndroidWelcomeLibraries",
                Interaction.CONFIRM_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                3,
                MEASURED_OVER_DEFAULT,
            ),
            WorkBudgets.Exception(
                "WelcomeLibrariesContent",
                Interaction.CONFIRM_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                3,
                MEASURED_OVER_DEFAULT,
            ),
            WorkBudgets.Exception("AndroidDialog", Interaction.OPEN_CODE_ENTRY, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.SWITCH_LIBRARY, 6, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.LEAVE_OPEN_LIBRARY, 9, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.OPEN_ADD_LIBRARY, 33, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.CONFIRM_LIBRARY_REMOVAL, 5, MEASURED_OVER_DEFAULT),
        )
}
