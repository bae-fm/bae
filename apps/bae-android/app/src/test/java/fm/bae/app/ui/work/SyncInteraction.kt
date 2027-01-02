package fm.bae.app.ui.work

/** An interaction with the Sync page's status, performed and checked as an [Interaction] is. */
enum class SyncInteraction : BudgetedInteraction {
    /** Update on the Sync page opens the page of the place the person got bae from. */
    OPEN_UPDATE_PAGE,

    /** Update on the Sync page says that no app opened the page, on a device where none does. */
    OPEN_UPDATE_PAGE_WITH_NO_APP,
}
