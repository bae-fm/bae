package fm.bae.app

import org.json.JSONArray
import org.json.JSONObject

/**
 * [BaeTestApp] over a library of many albums, which the interaction tests of the library's browser and search open:
 * twelve albums by three artists, enough for the grid to scroll, and three works by two composers. "harbor" finds one
 * of each kind: an album, an artist, a track, a composer and a work.
 */
open class BrowseTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries get() = StartingLibraries.BuiltAtLaunch(fixture = ::fixture)

    private fun fixture(): JSONObject =
        JSONObject()
            .put("albums", JSONArray(ALBUMS.map { it.json() }))
            .put("playlists", JSONArray())
            .put("works", JSONArray(WORKS.map { it.json() }))
}

/** The artist of three of [BrowseTestApp]'s albums, first by name. */
const val HARBOR_ARTIST = "Harbor Kettle Choir"

/** The artist of five of [BrowseTestApp]'s albums, second by name. */
const val MARA_ARTIST = "Mara Quill"

/** The artist of four of [BrowseTestApp]'s albums, last by name. */
const val COLD_ARTIST = "The Cold Teaspoons"

/** The composer of two of [BrowseTestApp]'s works, first by name. */
const val HARBOR_COMPOSER = "Ada Harborne"

/** The composer of one of [BrowseTestApp]'s works, last by name. */
const val VALE_COMPOSER = "Bertram Vale"

/** The album of [BrowseTestApp] that "harbor" finds. */
const val HARBOR_ALBUM = "Harbor Glassworks"

/** The track of [HARBOR_ALBUM] that "harbor" finds. */
const val HARBOR_TRACK = "Harbor Thimble Song"

/** The other track of [HARBOR_ALBUM]. */
const val HARBOR_OTHER_TRACK = "Ferry Kettle Bell"

/** The work of [HARBOR_COMPOSER] that "harbor" finds, which [HARBOR_TRACK] performs. */
const val HARBOR_WORK = "Harbor Quilting Suite"

/** The album added first, last in the newest-first grid. */
const val OLDEST_ALBUM = "Winter Teaspoon Almanac"

/** The album added second. */
const val SECOND_OLDEST_ALBUM = "Amber Thimble Field"

/** The album added last, first in the newest-first grid. */
const val NEWEST_ALBUM = "Glass Bobbin Station"

/** The album added before [NEWEST_ALBUM]. */
const val SECOND_NEWEST_ALBUM = "Quiet Bobbin Engines"

private class Album(
    val title: String,
    val artist: String,
    val tracks: List<String> = listOf("$title Song 1", "$title Song 2"),
) {
    fun json(): JSONObject =
        JSONObject()
            .put("title", title)
            .put("artists", JSONArray(listOf(artist)))
            .put("tracks", JSONArray(tracks))
}

/** The albums in the order they were added, the oldest first. */
private val ALBUMS =
    listOf(
        Album(OLDEST_ALBUM, MARA_ARTIST),
        Album(SECOND_OLDEST_ALBUM, MARA_ARTIST),
        Album(HARBOR_ALBUM, HARBOR_ARTIST, listOf(HARBOR_TRACK, HARBOR_OTHER_TRACK)),
        Album("Copper Thimble Ledger", MARA_ARTIST),
        Album("Night Kettle Ferry", HARBOR_ARTIST),
        Album("Low Tide Ledger", MARA_ARTIST),
        Album("Salt Teacup Meridian", COLD_ARTIST),
        Album("Stone Ladle Garden", HARBOR_ARTIST),
        Album("Orchard Kettle Radio", MARA_ARTIST),
        Album("Paper Spoon Lanterns", COLD_ARTIST),
        Album(SECOND_NEWEST_ALBUM, COLD_ARTIST),
        Album(NEWEST_ALBUM, COLD_ARTIST),
    )

private class Work(
    val title: String,
    val composer: String,
    val album: String,
    val track: String,
) {
    fun json(): JSONObject =
        JSONObject()
            .put("title", title)
            .put("composers", JSONArray(listOf(composer)))
            .put("tracks", JSONArray(listOf(JSONObject().put("album", album).put("track", track))))
}

private val WORKS =
    listOf(
        Work(HARBOR_WORK, HARBOR_COMPOSER, HARBOR_ALBUM, HARBOR_TRACK),
        Work("Tide Ledger Studies", HARBOR_COMPOSER, "Low Tide Ledger", "Low Tide Ledger Song 1"),
        Work("Vale Thimble Nocturne", VALE_COMPOSER, "Salt Teacup Meridian", "Salt Teacup Meridian Song 1"),
    )
