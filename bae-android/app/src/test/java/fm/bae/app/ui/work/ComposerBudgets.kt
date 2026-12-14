package fm.bae.app.ui.work

/** The work budgets of the composers list and a composer's Works section: each interaction's measured counts. */
internal object ComposerBudgets {
    val noRootNode: List<WorkBudgets.NoRootNode> =
        listOf(
            WorkBudgets.NoRootNode("AndroidMenu", Interaction.OPEN_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidNowPlayingBarContainer", Interaction.OPEN_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("BarSubjectSlot", Interaction.OPEN_COMPOSER, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("DetailAnswer", Interaction.OPEN_COMPOSER, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("PersonTaskDialogs", Interaction.OPEN_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("androidMenuColor", Interaction.OPEN_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.OPEN_COMPOSER, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberHeaderGone", Interaction.OPEN_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberPersonRead", Interaction.OPEN_COMPOSER, 12, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenScope", Interaction.OPEN_COMPOSER, 12, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberSectionShown", Interaction.OPEN_COMPOSER, 5, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberSectionsShown", Interaction.OPEN_COMPOSER, 6, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidActivityButton", Interaction.CLOSE_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidMenu", Interaction.CLOSE_COMPOSER, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidNowPlayingBarContainer", Interaction.CLOSE_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("androidMenuColor", Interaction.CLOSE_COMPOSER, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.CLOSE_COMPOSER, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberComposerPage", Interaction.CLOSE_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberHeadingCollapse", Interaction.CLOSE_COMPOSER, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenRows", Interaction.CLOSE_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenScope", Interaction.CLOSE_COMPOSER, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidLibraryScreen", Interaction.SCROLL_COMPOSERS, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberHeadingCollapse", Interaction.SCROLL_COMPOSERS, 6, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenScope", Interaction.PULL_TO_RETRY_SYNC_ON_COMPOSERS, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidMenu", Interaction.OPEN_PART_FROM_PERSON, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidNowPlayingBarContainer", Interaction.OPEN_PART_FROM_PERSON, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("BarSubjectSlot", Interaction.OPEN_PART_FROM_PERSON, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("DetailAnswer", Interaction.OPEN_PART_FROM_PERSON, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("TrackPlaylistAddShown", Interaction.OPEN_PART_FROM_PERSON, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("androidMenuColor", Interaction.OPEN_PART_FROM_PERSON, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.OPEN_PART_FROM_PERSON, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("heldForMenu", Interaction.OPEN_PART_FROM_PERSON, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("menuActionsForScreenReaders", Interaction.OPEN_PART_FROM_PERSON, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("opensMenuOnLongPress", Interaction.OPEN_PART_FROM_PERSON, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberCanCreatePlaylist", Interaction.OPEN_PART_FROM_PERSON, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberDetailsOpens", Interaction.OPEN_PART_FROM_PERSON, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberHeaderGone", Interaction.OPEN_PART_FROM_PERSON, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberTrackActions", Interaction.OPEN_PART_FROM_PERSON, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberTrackPlaylistAdd", Interaction.OPEN_PART_FROM_PERSON, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.OPEN_WORKS_SECTION, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberScreenRows", Interaction.OPEN_WORKS_SECTION, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberWorkPage", Interaction.OPEN_PART_FROM_PERSON, 2, VALUE_OR_MODIFIER),
        )

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidIconButton", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 4, TWO_FORMS),
            WorkBudgets.Exception("AndroidLibraryRow", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 14, TWO_FORMS),
            WorkBudgets.Exception("AndroidSearchSection", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 5, LIST_BUILT_FOR_EACH_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidIconButton", Interaction.CLOSE_COMPOSER, Work.COMPOSITIONS, 5, TWO_FORMS),
            WorkBudgets.Exception("AndroidLibraryRow", Interaction.CLOSE_COMPOSER, Work.COMPOSITIONS, 20, TWO_FORMS),
            WorkBudgets.Exception("AndroidLibraryRow", Interaction.SCROLL_COMPOSERS, Work.COMPOSITIONS, 22, TWO_FORMS),
            WorkBudgets.Exception(
                "LibraryPageContent",
                Interaction.PULL_TO_RETRY_SYNC_ON_COMPOSERS,
                Work.COMPOSITIONS,
                2,
                RETRY_STARTS_AND_ENDS,
            ),
            WorkBudgets.Exception(
                "RetryIndicator",
                Interaction.PULL_TO_RETRY_SYNC_ON_COMPOSERS,
                Work.COMPOSITIONS,
                2,
                RETRY_STARTS_AND_ENDS,
            ),
            WorkBudgets.Exception("AndroidIconButton", Interaction.OPEN_PART_FROM_PERSON, Work.COMPOSITIONS, 2, TWO_FORMS),
            WorkBudgets.Exception("AndroidLibraryRow", Interaction.OPEN_PART_FROM_PERSON, Work.COMPOSITIONS, 10, TWO_FORMS),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.OPEN_PART_FROM_PERSON, Work.COMPOSITIONS, 6, TWO_FORMS),
            WorkBudgets.Exception("WorkDetailScreen", Interaction.OPEN_PART_FROM_PERSON, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidIconButton", Interaction.OPEN_WORKS_SECTION, Work.COMPOSITIONS, 2, TWO_FORMS),
            WorkBudgets.Exception("AndroidLibraryRow", Interaction.OPEN_WORKS_SECTION, Work.COMPOSITIONS, 16, TWO_FORMS),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.OPEN_COMPOSER, 8, EACH_ANSWER_A_FRAME),
            WorkBudgets.FrameException(Interaction.CLOSE_COMPOSER, 3, LIBRARY_THEN_ROWS),
            WorkBudgets.FrameException(Interaction.SCROLL_COMPOSERS, 21, FLING_FRAMES),
            WorkBudgets.FrameException(Interaction.PULL_TO_RETRY_SYNC_ON_COMPOSERS, 3, RETRY_STARTS_AND_ENDS),
            WorkBudgets.FrameException(Interaction.OPEN_PART_FROM_PERSON, 3, PRESS_THEN_PAGE_ANSWERS),
        )
}
