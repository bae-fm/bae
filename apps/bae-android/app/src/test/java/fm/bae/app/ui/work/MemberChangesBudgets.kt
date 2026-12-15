package fm.bae.app.ui.work

/**
 * The budget entries of the person's picture, which [WorkBudgets] adds to its own, each at the count measured in its
 * interaction.
 */
internal object MemberChangesBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidRow", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 4, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("PictureRows", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("AndroidRow", Interaction.SET_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("PictureRows", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        emptyList()
}
