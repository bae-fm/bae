package fm.bae.app.ui.work

/** The work budgets of the composers list and a composer's Works section: each interaction's measured counts. */
internal object ComposerBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidPersonPage", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_COMPOSER, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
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
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.PULL_TO_RETRY_SYNC_ON_COMPOSERS, 3, RETRY_STARTS_AND_ENDS),
            WorkBudgets.FrameException(Interaction.SCROLL_COMPOSERS, 21, FLING_FRAMES),
        )
}
