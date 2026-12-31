package fm.bae.app.ui.work

/** An interaction with the lightbox over a person's page, performed and checked as an [Interaction] is. */
enum class PersonLightboxInteraction : BudgetedInteraction {
    /** A tap on the round picture of a person's page opens their pictures. */
    OPEN_PERSON_LIGHTBOX,

    /** A swipe across the lightbox shows the person's next picture. */
    SWIPE_PERSON_LIGHTBOX,

    /** Close on the lightbox closes it. */
    CLOSE_PERSON_LIGHTBOX,
}
