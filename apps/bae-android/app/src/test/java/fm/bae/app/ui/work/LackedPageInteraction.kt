package fm.bae.app.ui.work

/**
 * An interaction with the page of an album or a work that the library lacks, performed and checked as an [Interaction]
 * is.
 */
enum class LackedPageInteraction : BudgetedInteraction {
    /** A tap on an album that the library lacks, on a person's page, opens its page. */
    OPEN_LACKED_ALBUM,

    /** Back on a lacked album's page returns to the person's page. */
    CLOSE_LACKED_ALBUM,

    /** View in library on a lacked album's page opens the album. */
    OPEN_ALBUM_FROM_LACKED_ALBUM,

    /** A tap on a work that the library lacks, on a person's page, opens its page. */
    OPEN_LACKED_WORK,

    /** Back on a lacked work's page returns to the person's page. */
    CLOSE_LACKED_WORK,

    /** A tap on a writer on a lacked work's page opens their page. */
    OPEN_WRITER_FROM_LACKED_WORK,

    /** A tap on a part that the library lacks, on a lacked work's page, opens its page. */
    OPEN_LACKED_PART,

    /** A tap on a part that the library holds, on a lacked work's page, opens the work. */
    OPEN_HELD_PART,

    /** View in library on a lacked work's page opens the work. */
    OPEN_WORK_FROM_LACKED_WORK,

    /** A tap on a work that the library holds, in a lacked album's credits, opens it. */
    OPEN_HELD_WORK_FROM_LACKED_ALBUM,

    /** A tap on a work that the library lacks, in a lacked album's credits, opens its page. */
    OPEN_LACKED_WORK_FROM_LACKED_ALBUM,

    /** A tap on a musician in a lacked album's credits opens their page. */
    OPEN_PERSON_FROM_LACKED_ALBUM,

    /** A tap on a work that the library lacks, in a track's Credits sheet, opens its page. */
    OPEN_LACKED_WORK_FROM_TRACK_CREDITS,
}
