package fm.bae.app

import org.json.JSONArray
import org.json.JSONObject

/**
 * [BaeTestApp] over a library of works, which the interaction tests of the composer list, a composer's page and a
 * work's page open: more composers than the list shows at once, and [PARTS_COMPOSER], who wrote more works than their
 * page's Works section lists, the first of them in two parts. Two albums' tracks perform that work and its parts.
 */
class WorksTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries get() = StartingLibraries.BuiltAtLaunch(fixture = ::fixture)

    private fun fixture(): JSONObject {
        val albums = listOf(filler(), suiteAlbum(SUITE_ALBUM), suiteAlbum(OTHER_SUITE_ALBUM))
        return JSONObject()
            .put("albums", JSONArray(albums))
            .put("playlists", JSONArray().put(JSONObject().put("name", WORKS_PLAYLIST).put("tracks", JSONArray())))
            .put("works", JSONArray(partsComposersWorks() + otherComposersWorks()))
    }
}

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

/** How many tracks each of [SUITE_ALBUM] and [OTHER_SUITE_ALBUM] has: together more than a work's page shows at once. */
private const val SUITE_TRACKS = 6

/** The album added last, so first in the newest-first grid. */
const val NEWEST_WORKS_ALBUM = OTHER_SUITE_ALBUM

/** The title of the track [number] of the suite album [album]. */
fun suiteTrack(
    album: String,
    number: Int,
): String = "$album Bell $number"

private const val FILLER_ALBUM = "Postcard Cabinet"

private val OTHER_WORKS = listOf("Kettle Study", "Orchard Study", "Paper Study", "Salt Study", UNLISTED_WORK)

private val OTHER_COMPOSERS = (1..19).map { "Composer %02d".format(it) } + LAST_COMPOSER

private fun fillerTrack(number: Int): String = "$FILLER_ALBUM Page $number"

private fun album(
    title: String,
    tracks: List<String>,
): JSONObject =
    JSONObject()
        .put("title", title)
        .put("artists", JSONArray(listOf("The Lamp Menders")))
        .put("tracks", JSONArray(tracks))

private fun filler(): JSONObject = album(FILLER_ALBUM, (1..OTHER_WORKS.size + OTHER_COMPOSERS.size).map(::fillerTrack))

private fun suiteAlbum(title: String): JSONObject = album(title, (1..SUITE_TRACKS).map { suiteTrack(title, it) })

private fun work(
    title: String,
    composer: String,
    tracks: List<Pair<String, String>>,
    partOf: String? = null,
): JSONObject =
    JSONObject()
        .put("title", title)
        .put("composers", JSONArray(listOf(composer)))
        .put("tracks", JSONArray(tracks.map { (album, track) -> JSONObject().put("album", album).put("track", track) }))
        .apply { if (partOf != null) put("part_of", partOf) }

/** [SUITE], which every track of both suite albums performs, its parts, which take turns at them, and [OTHER_WORKS]. */
private fun partsComposersWorks(): List<JSONObject> {
    val suiteTracks =
        listOf(SUITE_ALBUM, OTHER_SUITE_ALBUM).flatMap { album ->
            (1..SUITE_TRACKS).map { album to suiteTrack(album, it) }
        }
    val parts =
        listOf(FIRST_PART, SECOND_PART).mapIndexed { index, part ->
            val tracks = suiteTracks.filterIndexed { at, _ -> at % 2 == index }
            work(part, PARTS_COMPOSER, tracks, partOf = SUITE)
        }
    val others =
        OTHER_WORKS.mapIndexed { index, title ->
            work(title, PARTS_COMPOSER, listOf(FILLER_ALBUM to fillerTrack(index + 1)))
        }
    return listOf(work(SUITE, PARTS_COMPOSER, suiteTracks)) + parts + others
}

private fun otherComposersWorks(): List<JSONObject> =
    OTHER_COMPOSERS.mapIndexed { index, composer ->
        val track = fillerTrack(OTHER_WORKS.size + index + 1)
        work("Page Tune ${index + 1}", composer, listOf(FILLER_ALBUM to track))
    }
