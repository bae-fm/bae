package fm.bae.app.ui.work

/**
 * The budget entries of the person's picture, which [WorkBudgets] adds to its own, each at the count measured in its
 * interaction.
 */
internal object MemberChangesBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidRow", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("PictureRows", Interaction.REMOVE_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("AndroidRow", Interaction.SET_PICTURE, Work.COMPOSITIONS, 5, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("Avatar", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, AVATAR_NEW_PICTURE),
            WorkBudgets.Exception("ImageSlot", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ARRIVES),
            WorkBudgets.Exception("PictureRows", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ROWS_SAVE),
            WorkBudgets.Exception("SlotContent", Interaction.SET_PICTURE, Work.COMPOSITIONS, 3, PICTURE_ARRIVES),
            WorkBudgets.Exception("YouCard", Interaction.SET_PICTURE, Work.COMPOSITIONS, 2, YOU_CARD_SHOWS_PICTURE),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        emptyList()
}
