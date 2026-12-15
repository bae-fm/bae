package fm.bae.app

/** The composer of [SUITE] and of the works after it, first by name. */
const val PARTS_COMPOSER = "Ada Marrowby"

/** The composer last by name, past the first screen of the composer list. */
const val LAST_COMPOSER = "Composer 20"

/** The work of [PARTS_COMPOSER] in two parts, first by title. */
const val SUITE = "Copper Lantern Suite"

/** The first part of [SUITE]. */
const val FIRST_PART = "Lantern Suite: Dawn"

/** The second part of [SUITE]. */
const val SECOND_PART = "Lantern Suite: Dusk"

/** The work of [PARTS_COMPOSER] last by title, which their page lists only after See all. */
const val UNLISTED_WORK = "Zinc Postcard Waltz"

/** The first album by title that performs [SUITE]'s parts. */
const val SUITE_ALBUM = "Lantern Sessions"

/** The other album that performs [SUITE]'s parts, after [SUITE_ALBUM] by title. */
const val OTHER_SUITE_ALBUM = "Lantern Sessions Revisited"

/** The run's one playlist, which holds no track. */
const val WORKS_PLAYLIST = "Lamp songs"

/** The album added last, so first in the newest-first grid. */
const val NEWEST_WORKS_ALBUM = OTHER_SUITE_ALBUM

/** The title of the track [number] of the suite album [album]. */
fun suiteTrack(
    album: String,
    number: Int,
): String = "$album Bell $number"
