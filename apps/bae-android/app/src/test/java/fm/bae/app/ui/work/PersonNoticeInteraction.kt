package fm.bae.app.ui.work

/** An interaction with a person's Discogs data notice, performed and checked as an [Interaction] is. */
enum class PersonNoticeInteraction : BudgetedInteraction {
    /** A tap on a Discogs data notice of a person, on their page, pictures screen or editor, opens its page. */
    OPEN_PERSON_DISCOGS_NOTICE,

    /** A tap on the Discogs data notice that ends a field's source menu opens its page. */
    OPEN_SOURCE_MENU_DISCOGS_NOTICE,
}
