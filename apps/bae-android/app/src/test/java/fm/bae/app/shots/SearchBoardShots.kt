package fm.bae.app.shots

import android.os.Looper
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.unit.dp
import builds.shots.ShotRequest
import fm.bae.app.BridgeFixtures
import fm.bae.app.creditLineNamed
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.SEARCH_DEBOUNCE_MS
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.openTestLibrary
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.library.AndroidLibraryScreen
import fm.bae.app.ui.library.LibraryBrowserState
import fm.bae.app.ui.library.SearchResultsScreen
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.robolectric.Shadows.shadowOf
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_shared.BridgeCountLabel
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import java.time.Duration

/** The shots of the android.search.* boards: the library screen with its search bar open. */
class SearchBoardShots : BaeBoardShot() {
    @Test
    fun androidSearchResultsNone() =
        withSearch("android.search.results.none", "zzz") { session ->
            shot("android.search.results.none") { SearchScene(session, "zzz") }
        }

    /** Search open with nothing typed: the search bar in the header's place over the albums. */
    @Test
    fun androidSearchOpen() =
        shot("android.search.open") {
            ScreenScene {
                PlayingLibraryScreen(
                    state = remember { LibraryBrowserState().apply { searchOpen = true } },
                    nowPlayingBar = { Bar(playingLowTideHours) },
                )
            }
        }

    @Test
    fun androidSearchResults() =
        withSearch("android.search.results", "low tide", results = ::lowTideResults) { session ->
            shot("android.search.results") { SearchScene(session, "low tide") }
        }

    @Test
    fun androidSearchResultsFailed() =
        withSearch(
            "android.search.results.failed",
            "low tide",
            error = BridgeException.Diagnostic(BridgeErrorCategory.DatabaseBusy, "SqliteFailure(DatabaseBusy)"),
        ) { session -> shot("android.search.results.failed") { SearchScene(session, "low tide") } }

    /** A track result's menu open over the results: Play, Play next, Add to queue, Add to playlist…, Credits and Go to album. */
    @Test
    fun androidSearchTrackMenu() =
        withSearch("android.search.track-menu", "low tide", results = ::lowTideResults) { session ->
            shot("android.search.track-menu") {
                HeldRow("Harbor Lights") { SearchScene(session, "low tide") { TrackRowMenu(top = SEARCH_TRACK_MENU_TOP) } }
            }
        }

    /** Typed, but the answer has not landed: the results area is blank. */
    @Test
    fun androidSearchTyping() =
        withSearch("android.search.typing", "low ti", delivers = false) { session ->
            shot("android.search.typing") { SearchScene(session, "low ti") }
        }

    /**
     * Opens the library on a fake core that answers a search for [query] with [results] or [error], and runs [body]
     * on it. Nothing is set up while another scene is the one taken.
     */
    private fun withSearch(
        name: String,
        query: String,
        results: () -> BridgeSearchResults = { BridgeFixtures.searchResults() },
        error: BridgeException? = null,
        delivers: Boolean = true,
        body: (OpenLibrary) -> Unit,
    ) {
        assumeTrue(ShotRequest.directory != null && ShotRequest.selects(name))
        val handle =
            FakeAppHandle(searchResults = { results() }, initialSearchError = { error }, deliverSearchResultsImmediately = delivers)
        val session = openTestLibrary(handle)
        val search = session.libraryQueries.search
        try {
            search.activate(query)
            shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(SEARCH_DEBOUNCE_MS))
            assertTrue("Search did not answer", delivers == (search.state.value !is LiveQueryState.Waiting))
            body(session)
        } finally {
            search.deactivate()
        }
    }
}

/** The library screen with the search bar holding [query] over what [SearchResultsScreen] draws for [session]. */
@Composable
private fun SearchScene(
    session: OpenLibrary,
    query: String,
    overlay: @Composable BoxScope.() -> Unit = {},
) = ScreenScene {
    Box {
        Covers {
            val browser =
                remember {
                    LibraryBrowserState().apply {
                        searchOpen = true
                        searchQuery = query
                    }
                }
            AndroidLibraryScreen(
                state = browser,
                onShuffleLibrary = {},
                onLibraries = {},
                person = {},
                syncActivity = {},
                nowPlayingBar = { Bar(playingLowTideHours) },
            ) { modifier ->
                Box(modifier) {
                    SearchResultsScreen(
                        session = session,
                        query = query,
                        onSelectAlbum = {},
                        onSelectArtist = {},
                        onSelectComposer = {},
                        onSelectWork = {},
                    )
                }
            }
        }
        overlay()
    }
}

/** Where the board draws the first track's open menu, from the top of the screen. */
private val SEARCH_TRACK_MENU_TOP = 384.dp

/** What a search for "low tide" finds, as the board lists it: an album, an artist, two tracks and a work. */
private fun lowTideResults(): BridgeSearchResults {
    val lowTideHours = boardAlbums.first().album
    val copperSky = boardAlbums[3].album

    fun track(
        id: String,
        title: String,
        artist: String,
        album: String,
        seconds: Int,
    ) = BridgeFixtures.trackSearchResult(id).let {
        it.copy(
            display =
                it.display.copy(
                    title = title,
                    artistLine = creditLineNamed(artist),
                    albumTitle = album,
                    coverImage = PreviewData.imageRef(album),
                ),
            durationClock = PreviewData.durationClock(seconds.toULong() * 1_000uL),
        )
    }
    return BridgeFixtures.searchResults(
        albums =
            listOf(
                BridgeFixtures
                    .albumSearchResult(
                        lowTideHours.id,
                        lowTideHours.title,
                    ).copy(year = 1992, artistLine = lowTideHours.artistLine, cover = lowTideHours.cover),
            ),
        artists =
            listOf(
                BridgeFixtures.artistSummary("artist-1", "Mara Quill").copy(
                    countLine = BridgeCountLabel(key = "core.library.album_count", count = 24uL),
                    image = PreviewData.imageRef("Mara Quill"),
                ),
            ),
        tracks =
            listOf(
                track("trk-1", "Harbor Lights", "Mara Quill", lowTideHours.title, 272),
                track("trk-2", "Low Tide", "Odile Fen", copperSky.title, 238),
            ),
        works =
            listOf(
                BridgeFixtures
                    .workSummary(
                        "work-1",
                        "Low Tide Suite",
                    ).copy(composerNames = "Ada Lindqvist", representativeCover = PreviewData.imageRef("Blue Room Sessions")),
            ),
    )
}
